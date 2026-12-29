//! The exit (Benjamin, 22 Dec 2026): "Once the core is harvested, all cutters return to the
//! swarm, adding their mass to the mass total. haulers do the same. Once all ships are
//! deconstructed and their materials and energy are added to the swarm, the swarm files out a
//! lot like it came in, with the circle dissipating into a small arc that flies out of orbit
//! and to the main swarm ... we will store the materials collected and add it to our total
//! swarm mass in the meta game. energy is just lost, presumed consumed in the travel back."
//!
//! The phases (`[exit]` in the economy), begun when the core is harvested with `launch.at_core`:
//! - **Recall.** Nothing more is built or researched and no cutter goes out again: each comes
//!   home to its flock's hauler and is recycled into it (as a worn-out cutter is, slots.rs); a
//!   flock with none left sends its hauler up to unload; a hauler idle at the swarm is broken
//!   down into it. Over when every cutter and hauler is in (or after `recall_s`, the rest taken
//!   in at once).
//! - **Breaking down.** The cargo ships and energy barges are broken down one by one over
//!   `scrap_s`, their hulls' mass back into the swarm; the furnace ship's fuel too.
//! - **Departure.** The swarm draws in to a short arc (`arc` radians either side) and climbs out
//!   of orbit `out_m` over `depart_s`, the way it came. Then the run is over (`launched_at`): what
//!   the swarm holds is the haul, its energy spent on the way home.

use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Phase {
    #[default]
    None = 0,
    Recall = 1,
    Scrap = 2,
    Depart = 3,
    Gone = 4,
}

impl Phase {
    fn from_u8(v: u8) -> Phase {
        match v {
            1 => Phase::Recall,
            2 => Phase::Scrap,
            3 => Phase::Depart,
            4 => Phase::Gone,
            _ => Phase::None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub phase: Phase,
    /// When the phase began (tick).
    pub since: u64,
    /// Mass back from cutters, haulers and ships (kg), and the haul at the end (kg).
    pub recovered_kg: f64,
    pub haul_kg: f64,
    /// Energy the swarm left with, lost on the way home (E).
    pub energy_lost: f64,
    /// The mother swarm as the departure began: its reach and height.
    pub half0: f64,
    pub radius0: f64,
    /// Ships left to break down when the phase began (cargo, barges, the furnace ship), for pacing.
    pub to_scrap: u32,
    /// Ships being broken down now: (0 a barge, 1 a cargo ship, 2 the furnace ship; its id: a
    /// barge's seed, a cargo ship's place in the line; when it began, tick). Each stays `scrap_each_s`
    /// while the screen takes it apart, then goes, its mass into the swarm.
    pub scrapping: Vec<(u8, u64, u64)>,
    /// What came home to be broken down, counted as the recall began: cutters, haulers, cargo
    /// ships, energy barges, the furnace ship (the master swarm's book keeps them as parts).
    pub home_units: [u32; 5],
}


/// The exit, for the screen.
#[derive(Clone, Debug, Default)]
pub struct ExitView {
    /// 0 none, 1 recall, 2 breaking down, 3 departure, 4 gone.
    pub phase: u8,
    /// When the phase began and how long it may last (game s).
    pub since: f64,
    pub dur: f64,
    pub recovered_kg: f64,
    pub haul_kg: f64,
    pub energy_lost: f64,
    /// Ships being taken apart: (kind 0 barge, 1 cargo ship, 2 furnace ship; id; since, game s).
    pub scrap: Vec<(u8, u64, f64)>,
    /// Seconds each ship takes to be taken apart (`exit.scrap_each_s`).
    pub scrap_each_s: f64,
    /// The departure's shape: the mother swarm's half arc and height when it began, the arc it
    /// draws in to and how far out it climbs (for the screen to draw it every frame by
    /// `depart_shape`, not once a game second as the simulation moves it).
    pub half0: f64,
    pub radius0: f64,
    pub arc: f64,
    pub out_m: f64,
}

/// The mother swarm leaving orbit, `u` of the way through the departure (0 to 1): its half arc
/// drawn in to `arc` over the first 40%, then climbing `out_m` out from 35% on. (Half arc, height.)
pub fn depart_shape(half0: f64, radius0: f64, arc: f64, out_m: f64, u: f64) -> (f64, f64) {
    let u = u.clamp(0.0, 1.0);
    let draw_in = (u / 0.4).min(1.0);
    let e = draw_in * draw_in * (3.0 - 2.0 * draw_in);
    let half = half0 + (arc.min(half0) - half0) * e;
    let climb = ((u - 0.35) / 0.65).clamp(0.0, 1.0);
    (half, radius0 + out_m * climb * climb)
}

impl Sim {
    /// Whether the exit has begun (nothing more is built, researched or sent out).
    pub(crate) fn exiting(&self) -> bool {
        self.exit.phase != Phase::None
    }

    /// Whether cutters are being called home.
    pub(crate) fn recalling(&self) -> bool {
        self.exit.phase >= Phase::Recall
    }

    /// The core harvested: the exit begins.
    pub(crate) fn exit_begin(&mut self) {
        if self.exiting() {
            return;
        }
        self.exit.phase = Phase::Recall;
        self.exit.since = self.tick;
        self.exit.home_units = [
            self.harvesters_alive().min(u32::MAX as u64) as u32,
            self.haulers.iter().filter(|h| h.alive).count() as u32,
            self.cargo_ships.len() as u32,
            self.store.ships.len() as u32,
            (self.eco.furnace.enabled && !self.exit_furnace_gone) as u32,
        ];
        self.calls.clear();
        self.director_log_push("the core is harvested: the swarm calls its cutters home".to_string());
    }

    fn exit_next(&mut self, p: Phase) {
        self.exit.phase = p;
        self.exit.since = self.tick;
    }

    /// Ships still to break down: barges, cargo ships, and the furnace ship.
    fn exit_ships_left(&self) -> usize {
        self.store.ships.len() + self.cargo_ships.len() + (self.eco.furnace.enabled && !self.exit_furnace_gone) as usize
    }

    /// Recycle `kg` of a unit straight into the swarm.
    fn exit_recover(&mut self, kg: f64) {
        self.mass += kg;
        self.recovered_mass += kg;
        self.exit.recovered_kg += kg;
    }

    /// Once a second, while the exit runs.
    pub(crate) fn exit_work(&mut self) {
        if !self.exiting() {
            return;
        }
        let spec = self.eco.exit.clone();
        let since_s = (self.tick - self.exit.since) as f64 * self.eco.tick_s;
        match self.exit.phase {
            Phase::None | Phase::Gone => {}
            Phase::Recall => {
                self.calls.clear();
                // Flocks with cutters still out and no hauler there or on its way: an idle one is
                // sent back down for them (those away unloading when the recall began never
                // went back, the fleet commander standing down).
                let mut needy: Vec<usize> = (0..self.slot_flocks.len().min(self.hubs.len()))
                    .filter(|&h| self.slot_flocks[h].n > 0 && !self.haulers.iter().any(|x| x.alive && x.site == h && matches!(x.state, HaulerState::Working | HaulerState::Returning)))
                    .collect();
                // A flock with no cutters left sends its hauler up; a hauler idle at the swarm
                // is broken down into it, once no flock needs it.
                for k in 0..self.haulers.len() {
                    if !self.haulers[k].alive {
                        continue;
                    }
                    let site = self.haulers[k].site;
                    let empty = self.slot_flocks.get(site).is_none_or(|f| f.n == 0 && f.trips.is_empty());
                    match self.haulers[k].state {
                        HaulerState::Working | HaulerState::Returning if empty => self.release_hauler(k),
                        // (Its load was booked as it came in: the unloading is cut short, a big
                        // load's being minutes.)
                        HaulerState::Unloading => {
                            let soon = self.tick + self.ticks(5.0);
                            if self.haulers[k].t1 > soon {
                                self.haulers[k].t1 = soon;
                            }
                        }
                        HaulerState::Idle if !needy.is_empty() => {
                            let h = needy.pop().unwrap();
                            self.send_to_dock(k, h, 0);
                        }
                        HaulerState::Idle => {
                            self.haulers[k].alive = false;
                            self.haulers_retired += 1;
                            self.haulers_moved = true;
                            let m = self.eco.hauler.mass_cost;
                            self.exit_recover(m);
                        }
                        _ => {}
                    }
                }
                let cutters = self.harvesters_alive();
                let haulers = self.haulers.iter().filter(|h| h.alive).count();
                if crate::flag!("DFT_EXITDBG") {
                    let st: Vec<String> = self.haulers.iter().filter(|h| h.alive).map(|h| format!("{:?}{:.0}", h.state, (h.t1 as f64 - self.tick as f64) * self.eco.tick_s)).collect();
                    eprintln!("exit recall {since_s:.0} s: cutters {cutters} (slots {}, packet {}, far {}, flown {}), haulers {}", self.slot_count(), self.packet, self.far.total, self.alive_count, st.join(" "));
                }
                if (cutters == 0 && haulers == 0) || since_s >= spec.recall_s {
                    // (Any still out after `recall_s` are taken in at once: the rest of the
                    // packet and the far field are counts with no flights to see.)
                    let left = cutters as f64 * self.eco.harvester.mass_cost;
                    self.exit_recover(left);
                    self.packet = 0;
                    for k in 0..self.haulers.len() {
                        if self.haulers[k].alive {
                            self.haulers[k].alive = false;
                            self.haulers_moved = true;
                            let m = self.eco.hauler.mass_cost + self.haulers[k].credited;
                            self.exit_recover(m);
                        }
                    }
                    self.exit.to_scrap = self.exit_ships_left() as u32;
                    self.exit_next(Phase::Scrap);
                    self.director_log_push("every cutter and hauler home: the fleet is broken down".to_string());
                }
            }
            Phase::Scrap => {
                // One ship begun every so often, evenly over `scrap_s`: barges first, then the
                // cargo ships (the founding one last), the furnace ship at the end; each goes
                // `scrap_each_s` after it was begun.
                let n = self.exit.to_scrap.max(1) as f64;
                let begun = self.exit.scrapping.len() as f64 + (self.exit.to_scrap as usize - self.exit_ships_left()) as f64;
                let due = ((since_s / spec.scrap_s.max(1.0)) * n).floor() + 1.0;
                if begun < due.min(n) {
                    let barges_begun = self.exit.scrapping.iter().filter(|x| x.0 == 0).count();
                    let cargo_begun = self.exit.scrapping.iter().filter(|x| x.0 == 1).count();
                    let now = self.tick;
                    if barges_begun < self.store.ships.len() {
                        let seed = self.store.ships[self.store.ships.len() - 1 - barges_begun].seed;
                        self.exit.scrapping.push((0, seed, now));
                    } else if cargo_begun < self.cargo_ships.len() {
                        let k = (self.cargo_ships.len() - 1 - cargo_begun) as u64;
                        self.exit.scrapping.push((1, k, now));
                    } else if self.eco.furnace.enabled && !self.exit.scrapping.iter().any(|x| x.0 == 2) && !self.exit_furnace_gone {
                        self.exit.scrapping.push((2, 0, now));
                    }
                }
                // Those taken apart: gone, their mass into the swarm.
                let ready: Vec<(u8, u64, u64)> = self.exit.scrapping.iter().copied().filter(|x| (self.tick - x.2) as f64 * self.eco.tick_s >= spec.scrap_each_s).collect();
                for (kind, id, _) in ready {
                    self.exit.scrapping.retain(|x| !(x.0 == kind && x.1 == id));
                    match kind {
                        0 => {
                            if let Some(i) = self.store.ships.iter().position(|x| x.seed == id) {
                                let s = self.store.ships.remove(i);
                                let kg = self.eco.energy.seg_mass * s.segs as f64;
                                self.exit_recover(kg);
                                if self.eco.accumulator.enabled {
                                    self.grid.cap = self.swarm_cache() + self.store.cap(self.seg_e(), self.cell_mult(), self.cell_level());
                                    self.energy = self.energy.min(self.grid.cap.max(self.swarm_cache()));
                                }
                            }
                        }
                        1 => {
                            if (id as usize) < self.cargo_ships.len() {
                                self.cargo_ships.remove(id as usize);
                                let kg = if id == 0 { self.eco.arrival.cargo_kg } else { self.eco.storage.hull_kg };
                                self.exit_recover(kg);
                            }
                        }
                        _ => {
                            // The furnace ship: its hull and the fuel left in it.
                            let fuel: f64 = self.fuel_bunker.iter().sum();
                            for b in self.fuel_bunker.iter_mut() {
                                *b = 0.0;
                            }
                            self.exit_recover(fuel);
                            self.exit_furnace_gone = true;
                        }
                    }
                }
                if self.exit_ships_left() == 0 && self.exit.scrapping.is_empty() && since_s >= spec.scrap_s {
                    self.exit.half0 = self.mother.half;
                    self.exit.radius0 = self.mother.radius;
                    self.exit_next(Phase::Depart);
                    self.director_log_push("the swarm leaves orbit".to_string());
                }
            }
            Phase::Depart => {
                if since_s >= spec.depart_s {
                    // (The mother swarm's own grown body goes home with it: it is the swarm that
                    // flies (the accuracy critic, 23 Dec).)
                    let grown = self.mother.grown_kg;
                    self.mother.grown_kg = 0.0;
                    self.exit_recover(grown);
                    self.exit.haul_kg = self.mass.max(0.0);
                    self.exit.energy_lost = self.energy.max(0.0);
                    self.energy = 0.0;
                    self.exit_next(Phase::Gone);
                    let t = self.time();
                    self.ready_at.get_or_insert(t);
                    self.launched_at = Some(t);
                    self.seed_mass = self.eco.launch.seed_mass_k * (self.delivered_credited / 1000.0).sqrt();
                    let msg = format!("the swarm is gone with {:.0} t", self.exit.haul_kg / 1000.0);
                    self.director_log_push(msg);
                }
            }
        }
    }

    /// Each tick of the departure: the swarm draws in to a short arc, then climbs out of orbit
    /// (the mother swarm's own numbers, which the screen draws).
    pub(crate) fn exit_mother(&mut self) -> bool {
        if self.exit.phase != Phase::Depart {
            return false;
        }
        let spec = &self.eco.exit;
        let u = ((self.tick - self.exit.since) as f64 * self.eco.tick_s / spec.depart_s.max(1.0)).clamp(0.0, 1.0);
        let (half, radius) = depart_shape(self.exit.half0, self.exit.radius0, spec.arc, spec.out_m, u);
        self.mother.half = half;
        self.mother.radius = radius;
        true
    }

    pub fn exit_view(&self) -> ExitView {
        let s = &self.eco.exit;
        let dur = match self.exit.phase {
            Phase::Recall => s.recall_s,
            Phase::Scrap => s.scrap_s,
            Phase::Depart => s.depart_s,
            _ => 0.0,
        };
        let ts = self.eco.tick_s;
        ExitView { phase: self.exit.phase as u8, since: self.exit.since as f64 * ts, dur, recovered_kg: self.exit.recovered_kg, haul_kg: self.exit.haul_kg, energy_lost: self.exit.energy_lost, scrap: self.exit.scrapping.iter().map(|&(k, id, t)| (k, id, t as f64 * ts)).collect(), scrap_each_s: self.eco.exit.scrap_each_s, half0: self.exit.half0, radius0: self.exit.radius0, arc: s.arc, out_m: s.out_m }
    }

    pub(super) fn exit_save(&self, o: &mut crate::save::W) {
        let e = &self.exit;
        o.u8(e.phase as u8);
        o.u64(e.since);
        for v in [e.recovered_kg, e.haul_kg, e.energy_lost, e.half0, e.radius0] {
            o.f64(v);
        }
        o.u32(e.to_scrap);
        o.u32(e.scrapping.len() as u32);
        for &(k, id, t) in &e.scrapping {
            o.u8(k);
            o.u64(id);
            o.u64(t);
        }
        o.u8(self.exit_furnace_gone as u8);
        for v in self.exit.home_units {
            o.u32(v);
        }
    }

    pub(super) fn exit_load(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        let phase = Phase::from_u8(r.u8()?);
        let since = r.u64()?;
        let v: Vec<f64> = (0..5).map(|_| r.f64()).collect::<Result<_, _>>()?;
        let to_scrap = r.u32()?;
        let mut scrapping = Vec::new();
        for _ in 0..r.u32()? {
            scrapping.push((r.u8()?, r.u64()?, r.u64()?));
        }
        self.exit_furnace_gone = r.u8()? == 1;
        for v in self.exit.home_units.iter_mut() {
            *v = r.u32()?;
        }
        self.exit = State { phase, since, recovered_kg: v[0], haul_kg: v[1], energy_lost: v[2], half0: v[3], radius0: v[4], to_scrap, home_units: [0; 5], scrapping };
        Ok(())
    }
}

