//! Haulers: big drones that hang at a flock's drop-off point, take the
//! cutters' loads, lift full to the mother swarm, unload, and wait there to
//! be sent again. Where they go and how many there are is the fleet
//! commander's (units/fleet.rs). Also what the screen draws of them
//! (`HaulerView`).
//!
//! Unit file: the hauler's own behaviour; the platform calls `hauler_work`
//! once a game second.

use super::*;

/// What a hauler is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HaulerState {
    /// Hanging at its drop-off point, taking loads.
    Working,
    /// Flying up to the mother swarm, full.
    Lifting,
    Unloading,
    /// Flying to the drop-off point it was sent to.
    Returning,
    /// Free at the mother swarm, waiting for a call.
    Idle,
}

/// A hauler: a big drone sent to one drop-off point at a time (`dock` of
/// flock `site`).
#[derive(Debug, Clone)]
pub struct Hauler {
    /// Its own number for its life (see `Sim::haulers`).
    pub id: u32,
    pub site: usize,
    pub dock: usize,
    pub state: HaulerState,
    /// kg aboard, and what it is worth credited.
    pub load: f64,
    pub credited: f64,
    /// The flight under way: from, to, and when it leaves and arrives (ticks).
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub t0: u64,
    pub t1: u64,
    pub life_left: f64,
    pub alive: bool,
    /// When it last lifted off for the mother swarm (tick), to time its trip.
    pub lift_at: u64,
    /// When it came to its drop-off point (tick): its stay is timed from it.
    pub since: u64,
    /// What its load is made of (for drawing).
    pub mix: Mix6,
    /// Its lever tiers (cargo, flight speed, agility: `HAULER_LEVERS`), and
    /// what they make of it: its hold (kg), and its cruising speed and
    /// acceleration as multiples of a tier-0 hauler's (Benjamin, 15 Dec:
    /// "flight speed and agility are the levers for the thrusters").
    pub tiers: [u8; 3],
    pub cap: f64,
    pub vmul: f64,
    pub amul: f64,
    /// A refit under way, by couriers from the mother swarm.
    pub refit: Option<Refit>,
    /// Its flight's share spent speeding up, and again slowing down (for
    /// drawing it as the simulation times it).
    pub ramp: f32,
}

/// The hauler's levers, in the order of `Hauler::tiers` (data/levers.toml).
pub const HAULER_LEVERS: [&str; 3] = ["cargo", "flight_speed", "agility"];

/// A refit (Benjamin, 15 Dec 2026: "have couriers descend, envelop a unit,
/// and upgrade it in situ"): the tiers it brings; when the couriers leave
/// the mother swarm, reach the unit, and are done (ticks).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Refit {
    pub to: [u8; 3],
    pub start: u64,
    pub work: u64,
    pub end: u64,
}

/// A hauler as the screen needs it: it flies from `from` to `to` between
/// game times t0 and t1 (easing in and out), and is `fill` full (0 to 1).
#[derive(Debug, Clone, Copy)]
pub struct HaulerView {
    pub from: (f64, f64),
    pub to: (f64, f64),
    /// Its flying height (distance from the centre): see route_at.
    pub cruise: f64,
    pub t0: f64,
    pub t1: f64,
    /// When it came to its drop-off point (game seconds), working.
    pub since: f64,
    pub fill: f32,
    pub state: HaulerState,
    /// What its load is made of, and which hauler it is (for drawing).
    pub mix: Mix6,
    pub id: u32,
    /// Its lever tiers, its flight's share spent speeding up at each end,
    /// and a refit under way: its tiers to be, and when its couriers leave,
    /// reach it and are done (game seconds).
    pub tiers: [u8; 3],
    pub ramp: f32,
    pub refit: Option<([u8; 3], f64, f64, f64)>,
}

/// Where along a flight (0 to 1) it is at a share `k` of its time:
/// speeding up evenly over the first `ramp` of it, cruising, then slowing
/// down evenly over the last (the simulation's own timing, t = d/v + v/a);
/// with no ramp given, eased.
pub fn flight_share(k: f64, ramp: f64) -> f64 {
    let k = k.clamp(0.0, 1.0);
    if ramp <= 1e-4 {
        return k * k * (3.0 - 2.0 * k);
    }
    let r = ramp.min(0.5);
    let top = 1.0 / (1.0 - r);
    if k < r {
        0.5 * top * k * k / r
    } else if k > 1.0 - r {
        let u = 1.0 - k;
        1.0 - 0.5 * top * u * u / r
    } else {
        0.5 * top * r + top * (k - r)
    }
}

impl HaulerView {
    pub fn at(&self, t: f64) -> (f64, f64) {
        let k = if self.t1 > self.t0 { ((t - self.t0) / (self.t1 - self.t0)).clamp(0.0, 1.0) } else { 1.0 };
        if self.state == HaulerState::Working {
            let k = k * k * (3.0 - 2.0 * k);
            // Drifting after its drop-off point: straight, eased.
            return (self.from.0 + (self.to.0 - self.from.0) * k, self.from.1 + (self.to.1 - self.from.1) * k);
        }
        route_at(self.from, self.to, self.cruise, flight_share(k, self.ramp as f64))
    }
}

impl Sim {
    /// A working hauler at site h with the most room, if any.
    pub(super) fn hauler_at(&self, h: usize) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        let mut look = |i: usize, hl: &Hauler| {
            if hl.alive && hl.site == h && hl.state == HaulerState::Working && hl.load < hl.cap && best.is_none_or(|(_, l)| hl.load < l) {
                best = Some((i, hl.load));
            }
        };
        if self.haulers_moved {
            for (i, hl) in self.haulers.iter().enumerate() {
                look(i, hl);
            }
        } else if let Some(v) = self.hauler_by_site.get(h) {
            for &i in v {
                look(i, &self.haulers[i]);
            }
        }
        best.map(|b| b.0)
    }

    /// Hand a drone's hold to hauler k.
    pub(super) fn unload_into(&mut self, id: u32, k: usize) {
        let d = &mut self.drones[id as usize];
        let (kg, cr) = (d.hold, d.hold_cr);
        d.hold = 0.0;
        d.hold_cr = 0.0;
        let cap = self.haulers[k].cap;
        let was = self.haulers[k].load;
        self.haulers[k].load += kg;
        if was < cap && self.haulers[k].load >= cap {
            self.hauler_filled(k);
        }
        self.haulers[k].credited += cr;
        self.window_delivered += kg;
        // Its cargo, made of what its flock has been cutting.
        let home = self.drones[id as usize].home;
        if let Some(fm) = self.flock_mix.get(home).copied() {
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

    /// Where a hauler from flock h unloads: the nearest point of the mother
    /// swarm (it takes loads anywhere along its length).
    pub fn rendezvous(&self, h: usize) -> (f64, f64) {
        let (x, y) = self.site_pos(h);
        // Straight up if the mother swarm is overhead, else its nearer end.
        let a = y.atan2(x);
        let m = self.mother;
        let a = if ang_dist(a, m.centre) <= m.half {
            a
        } else if ang_dist(a, m.centre + m.half) <= ang_dist(a, m.centre - m.half) {
            m.centre + m.half
        } else {
            m.centre - m.half
        };
        let r = self.mother_radius();
        (a.cos() * r, a.sin() * r)
    }

    /// Length (m) of a hauler's way from `a` to `b` (up, round, down).
    pub(super) fn hauler_way(&self, a: (f64, f64), b: (f64, f64)) -> f64 {
        route_len(a, b, route_cruise(a, b, self.world.planet.max_radius))
    }

    /// Seconds a hauler takes to fly a way of `way` m (as `hauler_way`
    /// measures it). Up to a flat body's trip (its drop-off point straight
    /// up to the mother swarm) at its own speed; further, it speeds up the
    /// longer the way, so no trip takes much over trip_cap times that.
    pub(super) fn hauler_trip_s(&self, way: f64) -> f64 {
        let spec = &self.eco.hauler;
        let v = spec.speed.max(1.0);
        let t = way.max(0.0) / v;
        let t0 = (spec.mother_alt_m - self.eco.fleet.dock_hover_m).max(50.0) / v;
        let extra = spec.trip_cap - 1.0;
        if extra <= 0.0 || t <= t0 {
            return t;
        }
        // Smooth: as fast as before at first, levelling off at the cap.
        t0 * (1.0 + extra * (1.0 - (-(t - t0) / (t0 * extra)).exp()))
    }

    /// A hauler's hold (kg), cruising speed and acceleration (as multiples
    /// of tier 0's) at lever tiers `t` (cargo, flight speed, agility).
    pub(crate) fn hauler_stats(&self, t: [u8; 3]) -> (f64, f64, f64) {
        let m = |i: usize| self.eco.lever_mult("hauler", HAULER_LEVERS[i], t[i]);
        (self.eco.hauler.capacity_kg * self.up_cached_cargo * m(0), m(1), m(2))
    }

    /// The hauler tiers the swarm has unlocked: each upgrade naming a hauler
    /// lever ("hauler.cargo") gives a tier a level, up to the lever's most.
    pub(crate) fn update_hauler_tiers(&mut self) {
        let mut t = [0u8; 3];
        for (i, u) in self.eco.upgrade.iter().enumerate() {
            let Some(l) = u.lever.as_deref().and_then(|l| l.strip_prefix("hauler.")) else { continue };
            if let Some(j) = HAULER_LEVERS.iter().position(|&k| k == l) {
                let most = self.eco.lever_max("hauler", l);
                t[j] = (t[j] as u32 + self.levels[i]).min(most as u32) as u8;
            }
        }
        self.hauler_tiers = t;
    }

    /// Seconds hauler k takes to fly a way of `way` m carrying `load` kg,
    /// and the share of it spent speeding up (and again slowing down): one
    /// equation of motion, t = d/v + v/a (or 2 sqrt(d/a) if it never reaches
    /// cruising speed), as the accuracy critic asked (15 Dec). A tier-0
    /// hauler half full takes `hauler_trip_s`, `accel_share` of it speeding
    /// up and slowing down; flight speed raises v, agility a; its hull
    /// weighs about a full hold's worth, so full it accelerates at three
    /// quarters of that, empty at one and a half.
    pub(super) fn hauler_flight_s(&self, k: usize, way: f64, load: f64) -> (f64, f32) {
        let t0 = self.hauler_trip_s(way).max(1e-3);
        let d = way.max(0.0);
        if d < 1e-3 {
            return (0.0, 0.0);
        }
        let ks = self.eco.hauler.accel_share.clamp(0.01, 0.5);
        let hl = &self.haulers[k];
        let v0 = d / ((1.0 - ks) * t0);
        let a0 = v0 / (ks * t0);
        let hull = self.eco.hauler.capacity_kg.max(1.0);
        let v = v0 * hl.vmul;
        let a = a0 * hl.amul * (1.5 * hull) / (hull + load.max(0.0));
        let (t, ta) = if d >= v * v / a { (d / v + v / a, v / a) } else { let ta = (d / a).sqrt(); (2.0 * ta, ta) };
        (t, (ta / t).clamp(0.0, 0.5) as f32)
    }

    /// The refit queue, each second: refits done are fitted; free places
    /// (at least `at_once_min`, one for every `per_fleet` haulers) go to
    /// working haulers behind the swarm's tiers, in order, each paid for at
    /// once (`part_share` of a hauler's cost for each tier it gains), its
    /// couriers setting off from the mother swarm overhead. A refit never
    /// holds a hauler back: one leaving its flock takes its new parts with
    /// it, fitted on the way.
    pub(super) fn refit_work(&mut self) {
        let now = self.tick;
        let want = self.hauler_tiers;
        let mut busy = 0usize;
        for k in 0..self.haulers.len() {
            let Some(r) = self.haulers[k].refit else { continue };
            if !self.haulers[k].alive {
                self.haulers[k].refit = None;
                continue;
            }
            if now >= r.end || self.haulers[k].state != HaulerState::Working {
                let (cap, vmul, amul) = self.hauler_stats(r.to);
                let hl = &mut self.haulers[k];
                hl.tiers = r.to;
                hl.cap = cap;
                hl.vmul = vmul;
                hl.amul = amul;
                hl.refit = None;
            } else {
                busy += 1;
            }
        }
        let alive = self.haulers.iter().filter(|h| h.alive).count();
        let rs = self.eco.refit.clone();
        let at_once = (rs.at_once_min as usize).max(alive / rs.per_fleet.max(1) as usize);
        if busy >= at_once {
            return;
        }
        let tick_s = self.eco.tick_s;
        for k in 0..self.haulers.len() {
            if busy >= at_once {
                break;
            }
            let hl = &self.haulers[k];
            if !hl.alive || hl.refit.is_some() || hl.state != HaulerState::Working || hl.tiers == want || hl.life_left < rs.min_life_s {
                continue;
            }
            let gain: u32 = (0..3).map(|i| want[i].saturating_sub(hl.tiers[i]) as u32).sum();
            let (m, e) = (self.eco.hauler.mass_cost * rs.part_share * gain as f64, self.eco.hauler.energy_cost * rs.part_share * gain as f64);
            if self.mass < m || self.energy - e < 5.0 * self.upkeep() {
                if crate::flag!("DFT_REFITDBG") && self.tick % self.ticks(10.0) == 0 {
                    eprintln!("refit waits: mass {:.0} of {m:.0}, energy {:.0} (needs {e:.0} over {:.0})", self.mass, self.energy, 5.0 * self.upkeep());
                }
                break;
            }
            self.mass -= m;
            self.spent_mass += m;
            self.energy -= e;
            let here = self.hauler_pos(k);
            let mother = self.rendezvous(self.haulers[k].site.min(self.hubs.len().saturating_sub(1)));
            let down = dist2(here, mother).sqrt() / rs.descend_mps.max(1.0);
            let work = now + (down / tick_s).ceil() as u64;
            let end = work + (rs.work_s / tick_s).ceil() as u64;
            self.haulers[k].refit = Some(Refit { to: want, start: now, work, end });
            if crate::flag!("DFT_REFITDBG") {
                eprintln!("refit: hauler {} at {:.1} s, from {:?} to {:?}, couriers there at {:.1} s, done {:.1} s", self.haulers[k].id, now as f64 * tick_s, self.haulers[k].tiers, want, work as f64 * tick_s, end as f64 * tick_s);
            }
            busy += 1;
        }
    }

    /// (Tests and tools.) Buy a level of upgrade `name` for nothing, as the
    /// player would (the hauler tiers follow). Returns whether there is one.
    pub fn test_buy(&mut self, name: &str) -> bool {
        let Some(i) = self.eco.upgrade.iter().position(|u| u.name == name) else { return false };
        self.levels[i] += 1;
        self.up_cached_cargo = self.up("cargo pods") * self.perk_cargo;
        self.update_hauler_tiers();
        true
    }

    /// (Tests and the screen.) The haulers' tiers, and how many are being
    /// refitted now.
    pub fn hauler_tier_counts(&self) -> (Vec<[u8; 3]>, usize) {
        let alive: Vec<&Hauler> = self.haulers.iter().filter(|h| h.alive).collect();
        (alive.iter().map(|h| h.tiers).collect(), alive.iter().filter(|h| h.refit.is_some()).count())
    }

    /// Pay for a hauler (economy on): its energy, and its parts from the
    /// parts stock, any it is short of made at once from the stockpile (or
    /// its mass, with no recipe). Returns whether it could.
    pub(super) fn pay_hauler(&mut self) -> bool {
        // With a factory, it is paid for when its bay starts on it: here,
        // only whether the queue has room.
        if self.factory() {
            let room = self.eco.production.hauler_orders_per_bay as usize * self.prod.bays_of(crate::production::Unit::Hauler);
            return self.prod.queued(crate::production::Unit::Hauler) < room;
        }
        let (e, m) = (self.eco.hauler.energy_cost, self.eco.hauler.mass_cost);
        if self.energy - e < 5.0 * self.upkeep() {
            return false;
        }
        if self.eco.recipe.hauler.parts.is_empty() {
            if self.mass < m {
                return false;
            }
            self.mass -= m;
            self.spent_mass += m;
        } else {
            match self.parts.build(&mut self.stock, &self.world.planet.mats.elements, &self.eco.recipe, &self.eco.recipe.hauler) {
                Some(kg) => self.stock_spent += kg,
                None => return false,
            }
        }
        self.energy -= e;
        true
    }

    /// A hauler for flock h: ordered from the factory (it comes when built),
    /// or straight away with no factory.
    pub(super) fn send_hauler(&mut self, h: usize) {
        if self.factory() {
            self.prod.orders.push_back(crate::production::Order::Hauler(h));
        } else {
            self.launch_hauler(h);
        }
    }

    /// A new hauler leaves the factory, free at the mother swarm over flock
    /// h for the fleet commander to send. (The seed swarm sets down with
    /// its first hauler already at its first flock's drop-off point.)
    pub(super) fn launch_hauler(&mut self, h: usize) {
        let at = self.rendezvous(h);
        self.haulers_moved = true;
        let id = self.next_hauler_id;
        self.next_hauler_id += 1;
        // (Built at the tiers the swarm has now: the performance critic.)
        let tiers = self.hauler_tiers;
        let (cap, vmul, amul) = self.hauler_stats(tiers);
        self.haulers.push(Hauler { id, site: h, dock: 0, state: HaulerState::Idle, load: 0.0, credited: 0.0, from: at, to: at, t0: self.tick, t1: self.tick, life_left: self.eco.hauler.life_s, alive: true, lift_at: 0, since: self.tick, mix: Default::default(), tiers, cap, vmul, amul, refit: None, ramp: 0.0 });
        if self.tick == 0 {
            self.place_docks();
            let k = self.haulers.len() - 1;
            let p = self.dock_pos(h, 0);
            let hl = &mut self.haulers[k];
            hl.state = HaulerState::Working;
            hl.from = p;
            hl.to = p;
        }
    }

    /// One second of hauler work: lift off when full (or relieved), unload,
    /// wait free at the mother swarm; wear out. Then the fleet commander's
    /// second (`fleet_work`).
    pub(super) fn hauler_work(&mut self) {
        let hq0 = crate::swarm::clock();
        let mut t_lost = 0.0;
        let mut t_spill = 0.0;
        let mut n_lost = 0;
        let dt = self.ticks(1.0) as f64 * self.eco.tick_s;
        // (What was brought lately fades: a few minutes' worth.)
        let fade = (-dt / 240.0).exp();
        for r in self.recent_mats.iter_mut() {
            *r *= fade;
        }
        let spec = self.eco.hauler.clone();
        self.refit_work();
        let mut arrived = Vec::new();
        for k in 0..self.haulers.len() {
            if !self.haulers[k].alive {
                continue;
            }
            let site = self.haulers[k].site.min(self.hubs.len() - 1);
            if self.flock.get(site).is_some_and(|f| f.dead) && matches!(self.haulers[k].state, HaulerState::Working | HaulerState::Returning) {
                // Its flock is gone: up to unload, then free for another call.
                self.release_hauler(k);
                continue;
            }
            let here = self.dock_pos(site, self.haulers[k].dock);
            let cur = self.hauler_pos(k);
            let fleet = &self.eco.fleet;
            let (drift_m_s, load_min_s) = (fleet.drift_m_s, fleet.load_min_s);
            let hot_here = self.contact_k((here.0.floor() as i64, here.1.floor() as i64)) > self.eco.harvester.melt_k;
            let now = self.tick;
            let hl = &mut self.haulers[k];
            hl.life_left -= dt;
            // On its way to a point that has moved since it set off: it turns
            // for where the point is now (it flew to the old spot and only
            // then drifted over, while its cutters went to the new one;
            // Benjamin, 13 Dec: "hauler staging positions are not in sync").
            if hl.state == HaulerState::Returning && now < hl.t1 && dist2(hl.to, here) > 0.25 {
                let left_s = (hl.t1 - now) as f64 * self.eco.tick_s;
                let gone = dist2(cur, here).sqrt() / (dist2(hl.from, hl.to).sqrt() / ((hl.t1 - hl.t0).max(1) as f64 * self.eco.tick_s)).max(1.0);
                hl.from = cur;
                hl.to = here;
                hl.t0 = now;
                hl.t1 = now + ((left_s.max(gone)) / self.eco.tick_s).ceil().max(1.0) as u64;
                self.haulers_moved = true;
            }
            let hl = &mut self.haulers[k];
            match hl.state {
                HaulerState::Working => {
                    // Its point moved: it follows, flying over at its own pace.
                    if dist2(hl.to, here) > 0.25 {
                        let way = dist2(cur, here).sqrt();
                        hl.from = cur;
                        hl.to = here;
                        hl.t0 = now;
                        hl.t1 = now + ((way / drift_m_s.max(0.1)) / self.eco.tick_s).ceil().max(1.0) as u64;
                    }
                    // Lava (or anything hotter than it can stand) over its
                    // spot: it melts where it stands, cargo and all.
                    if hot_here {
                        hl.life_left = 0.0;
                    }
                    let stayed = (now - hl.since) as f64 * self.eco.tick_s;
                    if (hl.load >= hl.cap && stayed >= load_min_s) || (hl.load > 0.0 && stayed >= spec.max_stay_s) {
                        if self.happenings.len() < 400 {
                            self.happenings.push((Happening::HaulerLift, here.0, here.1));
                        }
                        self.release_hauler(k);
                    }
                }
                HaulerState::Lifting if now >= hl.t1 => {
                    let (kg, cr) = (hl.load, hl.credited);
                    hl.mix = Default::default();
                    self.transit.take(kg, Some(&mut self.stock));
                    self.mats_take(kg, true);
                    let hl = &mut self.haulers[k];
                    hl.load = 0.0;
                    hl.credited = 0.0;
                    hl.state = HaulerState::Unloading;
                    hl.from = hl.to;
                    hl.t0 = now;
                    hl.t1 = now + (spec.unload_s / self.eco.tick_s).ceil() as u64;
                    if hl.lift_at > 0 {
                        // Its trip from lifting off to free again, for the director.
                        let trip = (hl.t1 - hl.lift_at) as f64 * self.eco.tick_s;
                        hl.lift_at = 0;
                        if let Some(f) = self.flock.get_mut(site) {
                            f.trip_s = if f.trip_s <= 0.0 { trip } else { f.trip_s * 0.7 + trip * 0.3 };
                        }
                    }
                    // Delivered to the mother swarm.
                    self.energy += kg / 1000.0 * self.eco.seed_swarm.processing_energy_per_tonne * self.up("processing yield");
                    self.mass += cr;
                    self.delivered_credited += cr;
                    // A share goes into the mother swarm itself, so it spreads.
                    if self.mother.half < std::f64::consts::PI {
                        let g = cr * self.eco.seed_swarm.mother_growth_share;
                        self.mass -= g;
                        self.spent_mass += g;
                        self.mother.grown_kg += g;
            // (Making good what blasts burnt off it first: thicker, not longer.)
            self.mother.lost_kg -= g.min(self.mother.lost_kg);
                    }
                }
                HaulerState::Unloading if now >= hl.t1 => {
                    // Free, waiting at the mother swarm for a call.
                    hl.state = HaulerState::Idle;
                    hl.t0 = now;
                    hl.t1 = now;
                }
                HaulerState::Returning if now >= hl.t1 => {
                    hl.state = HaulerState::Working;
                    hl.from = hl.to;
                    hl.t0 = now;
                    hl.t1 = now;
                    hl.since = now;
                    arrived.push((k, site, hl.dock));
                }
                _ => {}
            }
            if self.haulers[k].life_left <= 0.0 {
                // Broken down: it self-destructs where it is, and its cargo
                // falls out as cells (what isn't a whole cell stays on its
                // way, kept in the books).
                let tl = crate::swarm::clock();
                let at = self.hauler_pos(k);
                let hl = &mut self.haulers[k];
                hl.alive = false;
                let lost = std::mem::take(&mut hl.load);
                self.spill_cargo_as(at, lost, (0.0, 0.0), k as u64, true);
                let ts = crate::swarm::clock();
                self.haulers_lost += 1;
                let n = (self.eco.hauler.mass_cost / 100.0).round() as u32;
                self.explode(at, n.clamp(1, 40), 12.0);
                t_lost += crate::swarm::clock() - tl;
                t_spill += ts - tl;
                n_lost += 1;
            }
        }
        for (k, site, dock) in arrived {
            if !self.haulers[k].alive {
                continue;
            }
            // A relief: the one it relieves goes up to unload.
            let old: Vec<usize> = (0..self.haulers.len()).filter(|&j| j != k && self.haulers[j].alive && self.haulers[j].site == site && self.haulers[j].dock == dock && self.haulers[j].state == HaulerState::Working).collect();
            for j in old {
                self.release_hauler(j);
                self.fleet_books.reliefs += 1;
            }
            // Cutters waiting at this flock: those at this point unload and
            // go back to work; those at a point with no hauler fly over.
            let waiting = std::mem::take(&mut self.site_wait[site]);
            let mut keep = Vec::new();
            for (i, id) in waiting.into_iter().enumerate() {
                let d = &self.drones[id as usize];
                if !(d.alive && d.home == site && d.phase == Phase::Waiting) {
                    continue;
                }
                let at = d.dock as usize;
                if at == dock {
                    self.unload_into(id, k);
                    self.drones[id as usize].phase = Phase::Idle;
                    self.leg_changed(id);
                    // (Back to work over a few seconds, not all in one step.)
                    self.schedule(id, self.tick + (i as u64 % 30));
                } else if self.hauler_at_dock(site, at).is_none() {
                    let from = self.dock_pos(site, at);
                    self.drones[id as usize].phase = Phase::Idle;
                    self.drones[id as usize].trip_start = self.tick;
                    self.on_trip_count += 1;
                    self.head_home_to(id, from, dock, 0);
                    self.drones[id as usize].off_dock = true;
                    self.leg_changed(id);
                } else {
                    keep.push(id);
                }
            }
            self.site_wait[site].extend(keep);
        }
        let ha = crate::swarm::clock();
        self.haulers.retain(|h| h.alive);
        self.haulers_moved = true;
        let t = crate::swarm::clock();
        self.fleet_work();
        self.prof3[5] += crate::swarm::clock() - t;
        if crate::flag!("DFT_SLOW") && crate::swarm::clock() - hq0 > 0.05 {
            eprintln!("slow haulers at t {:.1}: {n_lost} lost in {:.0} ms (their cargo {:.0}), the arrivals {:.0} ms, the fleet {:.0} ms, all {:.0} ms ({} haulers)", self.time(), t_lost * 1e3, t_spill * 1e3, (ha - hq0 - t_lost) * 1e3, (crate::swarm::clock() - t) * 1e3, (crate::swarm::clock() - hq0) * 1e3, self.haulers.len());
            let v: Vec<String> = crate::swarm::EXPLODE_NS.iter().map(|a| format!("{:.0}", a.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e6)).collect();
            eprintln!("   their explosions, ms in all: craters {} | sappers caught, heat {} | scrap thrown {}", v[0], v[1], v[2]);
            let f: Vec<u64> = crate::bodies::FLING_NS.iter().map(|a| a.swap(0, std::sync::atomic::Ordering::Relaxed)).collect();
            eprintln!("   cells thrown: {} in all; finding the ground below {:.0} ms, landing {:.0} ms", f[2], f[0] as f64 / 1e6, f[1] as f64 / 1e6);
        }
    }

    /// Every hauler, for drawing.
    pub fn hauler_views(&self) -> Vec<HaulerView> {
        let ts = self.eco.tick_s;
        self.haulers
            .iter()
            .filter(|h| h.alive)
            .map(|h| {
                let (from, to) = (h.from, h.to);
                // (Working, it drifts after its point the short way, never climbing.)
                let cruise = if h.state == HaulerState::Working { len(from).max(len(to)) } else { route_cruise(from, to, self.world.planet.max_radius) };
                let refit = h.refit.map(|r| (r.to, r.start as f64 * ts, r.work as f64 * ts, r.end as f64 * ts));
                HaulerView { from, to, cruise, t0: h.t0 as f64 * ts, t1: h.t1 as f64 * ts, since: h.since as f64 * ts, fill: (h.load / h.cap.max(1.0)).min(1.0) as f32, state: h.state, mix: h.mix, id: h.id, tiers: h.tiers, ramp: h.ramp, refit }
            })
            .collect()
    }
}
