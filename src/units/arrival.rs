//! The arrival on a body (Benjamin, 21 Dec 2026): "An arrival, as we'll call it, goes in this
//! order. 1 - An accumulator, prefilled with fuel, makes landfall ahead of the swarm. It comes
//! alive and starts working. We're generating a bit of power to start. The main swarm then
//! streams in from space ... This swarm carries the seed material from the master swarm ... Once
//! the swarm is in place, it then proceeds to construct the first cargo ship. The swarm then
//! sends couriers to load the cargo ship with its cached material. The material economy then
//! starts to function. The swarm then builds its first energy storage ship. The swarm itself
//! comes with a default energy storage value of 50k, preloaded. Each energy ship will increase
//! that cap ... While the swarm is building its first energy storage, it also builds the first
//! hauler and sends the first flock of cutters down to begin gathering material ... I want the
//! basic setup to happen with actual material and energy."
//!
//! The phases (`Phase`), each a stretch of game time (`[arrival]` in data/economy.toml):
//! - **Landing.** The Accumulator is let go at landfall (accumulator.rs, as before), its hopper
//!   full and its first fuel in the bunker; until it hits the ground nothing else happens. It makes
//!   power into the swarm's own store, `cache_e`, which arrives full.
//! - **Streaming in.** The swarm comes down from space (drawn by the game), from the moment the
//!   Accumulator hits the ground, while it wakes and starts working.
//! - **Building the cargo ship**, from the seed material (`cargo_kg`).
//! - **Loading it.** The seed material goes from the swarm into the stockpile over `cargo_load_s`:
//!   till then there is nothing to build from, so nothing is built.
//! - **Building the energy storage ship.** The first is started empty (its hull from the
//!   stockpile); the first flock's cutters drop and its first hauler is sent the moment this
//!   begins, the hauler built in the factory as any other.
//! - **Done.** On as normal: more energy storage ships as the store fills, as before.
//!
//! Until the cargo ship is loaded (`holds`), nothing is built, no hauler is sent (they are kept
//! and sent then), the Accumulator sends no fuel down, and no energy storage ship is grown.

use super::*;

/// Where an arrival is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Phase {
    /// The Accumulator coming down and waking.
    #[default]
    Landing = 0,
    /// The swarm streaming in.
    StreamingIn,
    /// Its first cargo ship being built.
    BuildingCargo,
    /// The cargo ship being loaded with the seed material.
    LoadingCargo,
    /// Its first energy storage ship being built (its first hauler and flock going down).
    BuildingEnergyShip,
    /// On as normal.
    Done,
}

impl Phase {
    fn from_u8(v: u8) -> Phase {
        match v {
            0 => Phase::Landing,
            1 => Phase::StreamingIn,
            2 => Phase::BuildingCargo,
            3 => Phase::LoadingCargo,
            4 => Phase::BuildingEnergyShip,
            _ => Phase::Done,
        }
    }
}

/// An arrival under way (none: the old instant start, or done).
#[derive(Clone, Debug, Default)]
pub struct State {
    /// Whether this body began with an arrival.
    pub active: bool,
    pub phase: Phase,
    /// When the phase began (ticks).
    pub since: u64,
    /// The seed material still in the swarm (kg by element), and how much it brought in all.
    pub cached: Vec<f64>,
    pub seed_total: f64,
    /// The first flock's cutters, sent down when the energy storage ship is begun.
    pub cutters: u32,
    /// Flocks waiting for their first hauler (sent then).
    pub haulers: Vec<usize>,
}

/// An arrival as the game draws it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArrivalView {
    /// Whether this body began with an arrival (false: everything there from the start).
    pub active: bool,
    /// 0 landing, 1 streaming in, 2 building the cargo ship, 3 loading it, 4 building the energy
    /// storage ship, 5 done.
    pub phase: u8,
    /// When the phase began and how long it lasts (game s; the landing's length is the
    /// Accumulator's own, 0 here).
    pub since: f64,
    pub dur: f64,
    /// The seed material loaded into the cargo ship so far (0-1), and all it brought (kg).
    pub loaded: f64,
    pub seed: f64,
    /// How long the swarm takes to stream in (s), known before it starts (the edge markers).
    pub stream_s: f64,
}

impl Sim {
    /// Set up an arrival on a new body (from `with_perks`): the seed material held in the swarm,
    /// not the stockpile; the swarm's own store full and no energy storage ships; the first
    /// cutters kept back. True if there is one.
    pub(super) fn arrival_begin(&mut self, cutters: u32) -> bool {
        let spec = self.eco.arrival.clone();
        if !spec.enabled {
            return false;
        }
        let n = self.stock.kg.len().max(self.world.planet.mats.elements.list.len());
        let mut cached = vec![0.0; n];
        let parts: f64 = self.eco.production.start_refined.values().sum();
        for (sym, kg) in &self.eco.production.start_refined {
            if let Some(i) = self.world.planet.mats.elements.index(sym) {
                cached[i] += kg / parts.max(1.0) * spec.seed_kg;
            }
        }
        self.arrival = State { active: true, phase: Phase::Landing, since: self.tick, seed_total: cached.iter().sum(), cached, cutters, haulers: Vec::new() };
        self.store = crate::cells::Store::default();
        self.energy = spec.cache_e;
        self.grid.cap = spec.cache_e;
        true
    }

    /// Whether the arrival still holds the economy back (the cargo ship not loaded yet).
    pub(crate) fn arrival_holds(&self) -> bool {
        self.arrival.active && self.arrival.phase < Phase::BuildingEnergyShip
    }

    /// Whether energy storage ships are the arrival's to build now (not the store's own rule).
    pub(crate) fn arrival_building(&self) -> bool {
        self.arrival.active && self.arrival.phase < Phase::Done
    }

    /// The energy the swarm holds itself (E): what its energy storage ships' tanks are over.
    pub(crate) fn swarm_cache(&self) -> f64 {
        if self.arrival.active {
            self.eco.arrival.cache_e
        } else {
            0.0
        }
    }

    /// A hauler for flock `h` while the arrival holds: kept till the energy storage ship is begun.
    pub(crate) fn arrival_keep_hauler(&mut self, h: usize) -> bool {
        if !self.arrival_holds() {
            return false;
        }
        if !self.arrival.haulers.contains(&h) {
            self.arrival.haulers.push(h);
        }
        true
    }

    fn arrival_next(&mut self, phase: Phase) {
        self.arrival.phase = phase;
        self.arrival.since = self.tick;
    }

    /// Take `kg` of the seed material still in the swarm, from every element alike (kg taken).
    fn take_cached(&mut self, kg: f64) -> f64 {
        let left: f64 = self.arrival.cached.iter().sum();
        if left <= 0.0 {
            return 0.0;
        }
        let k = (kg / left).min(1.0);
        for c in self.arrival.cached.iter_mut() {
            *c -= *c * k;
        }
        left * k
    }

    /// One second of the arrival.
    pub(crate) fn arrival_work(&mut self) {
        if !self.arrival.active || self.arrival.phase == Phase::Done {
            return;
        }
        let spec = self.eco.arrival.clone();
        let since_s = (self.tick - self.arrival.since) as f64 * self.eco.tick_s;
        match self.arrival.phase {
            Phase::Landing => {
                // (The swarm pours in as soon as the Accumulator hits the ground (Benjamin, 21 Dec:
                // "have the swarm start pouring in as soon as the accumulator hits the ground"),
                // while it wakes. With no Accumulator, at once.)
                let down = !self.eco.accumulator.enabled || !self.eco.accumulator.drop || (self.acc_dropped && self.accumulators.first().is_some_and(|a| self.tick >= a.landed));
                if down {
                    self.arrival_next(Phase::StreamingIn);
                }
            }
            Phase::StreamingIn => {
                if since_s >= spec.swarm_in_s {
                    // The cargo ship's hull, from the seed material.
                    // (Seed material, never in the mass books: spent from the stockpile's, as the
                    // first barge's hull is. Booked as spent mass, the books were 3 t out by the end.)
                    let kg = self.take_cached(spec.cargo_kg);
                    self.stock_spent += kg;
                    self.arrival_next(Phase::BuildingCargo);
                }
            }
            Phase::BuildingCargo => {
                if since_s >= spec.cargo_build_s {
                    self.arrival_next(Phase::LoadingCargo);
                }
            }
            Phase::LoadingCargo => {
                // Into the stockpile, evenly over the loading.
                let left_s = (spec.cargo_load_s - since_s).max(0.0);
                let dt = self.ticks(1.0) as f64 * self.eco.tick_s;
                let k = if left_s <= dt { 1.0 } else { dt / left_s };
                if self.stock.kg.len() < self.arrival.cached.len() {
                    self.stock.kg.resize(self.arrival.cached.len(), 0.0);
                }
                if self.stock.refined.len() < self.arrival.cached.len() {
                    self.stock.refined.resize(self.arrival.cached.len(), 0.0);
                }
                for i in 0..self.arrival.cached.len() {
                    let kg = self.arrival.cached[i] * k;
                    self.arrival.cached[i] -= kg;
                    self.stock.kg[i] += kg;
                    self.stock.refined[i] += kg;
                }
                if left_s <= dt {
                    self.arrival_energy_ship();
                }
            }
            Phase::BuildingEnergyShip => {
                if since_s >= spec.eship_build_s {
                    self.store.full_since = self.tick;
                    self.arrival_next(Phase::Done);
                }
            }
            Phase::Done => {}
        }
    }

    /// The cargo ship loaded: the first energy storage ship begun, empty (its hull from the
    /// stockpile), the first flock's cutters sent down and the kept haulers sent.
    fn arrival_energy_ship(&mut self) {
        self.arrival_next(Phase::BuildingEnergyShip);
        let es = self.eco.energy.clone();
        let hull = es.seg_mass * es.start_segs as f64;
        // (Its hull from the stockpile's iron and the rest alike: what the stockpile holds, by share.)
        let held: f64 = self.stock.kg.iter().sum();
        if held > 0.0 {
            let k = (hull / held).min(1.0);
            for i in 0..self.stock.kg.len() {
                let t = self.stock.kg[i] * k;
                self.stock.kg[i] -= t;
                if i < self.stock.refined.len() {
                    self.stock.refined[i] = (self.stock.refined[i] - t).max(0.0);
                }
            }
            self.stock_spent += held * k;
        }
        // (None on the small start: the swarm's own store is all it has.)
        if es.start_segs > 0 {
            self.store.start_ship(es.start_segs, es.segs, self.tick);
        }
        let (seg_e, mult, level) = (self.seg_e(), self.cell_mult(), self.cell_level());
        self.grid.cap = self.swarm_cache() + self.store.cap(seg_e, mult, level);
        for _ in 0..self.arrival.cutters {
            self.spawn_harvester();
        }
        self.arrival.cutters = 0;
        self.next_free_build = self.tick + self.ticks(self.eco.seed_swarm.free_build_every_s);
        for h in std::mem::take(&mut self.arrival.haulers) {
            if !self.flock.get(h).is_some_and(|f| f.dead) {
                self.send_hauler(h);
            }
        }
    }

    /// The arrival, for drawing.
    pub fn arrival_view(&self) -> ArrivalView {
        let a = &self.arrival;
        let spec = &self.eco.arrival;
        let dur = match a.phase {
            Phase::Landing | Phase::Done => 0.0,
            Phase::StreamingIn => spec.swarm_in_s,
            Phase::BuildingCargo => spec.cargo_build_s,
            Phase::LoadingCargo => spec.cargo_load_s,
            Phase::BuildingEnergyShip => spec.eship_build_s,
        };
        let left: f64 = a.cached.iter().sum();
        let loaded = if !a.active || a.phase > Phase::LoadingCargo { 1.0 } else if a.phase < Phase::LoadingCargo { 0.0 } else { (1.0 - left / (a.seed_total - spec.cargo_kg).max(1.0)).clamp(0.0, 1.0) };
        ArrivalView { active: a.active, phase: a.phase as u8, since: a.since as f64 * self.eco.tick_s, dur, loaded, seed: a.seed_total, stream_s: spec.swarm_in_s }
    }

    pub(super) fn arrival_save(&self, o: &mut crate::save::W) {
        let a = &self.arrival;
        o.u8(a.active as u8);
        o.u8(a.phase as u8);
        o.u64(a.since);
        o.f64(a.seed_total);
        o.u32(a.cutters);
        o.u32(a.cached.len() as u32);
        for &c in &a.cached {
            o.f64(c);
        }
        o.u32(a.haulers.len() as u32);
        for &h in &a.haulers {
            o.u32(h as u32);
        }
    }

    pub(super) fn arrival_load(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        let active = r.u8()? == 1;
        let phase = Phase::from_u8(r.u8()?);
        let since = r.u64()?;
        let seed_total = r.f64()?;
        let cutters = r.u32()?;
        let n = r.u32()? as usize;
        let cached = (0..n).map(|_| r.f64()).collect::<Result<Vec<_>, _>>()?;
        let nh = r.u32()? as usize;
        let haulers = (0..nh).map(|_| r.u32().map(|v| v as usize)).collect::<Result<Vec<_>, _>>()?;
        self.arrival = State { active, phase, since, cached, seed_total, cutters, haulers };
        Ok(())
    }

    pub(super) fn arrival_hash(&self, mix: &mut dyn FnMut(u64)) {
        let a = &self.arrival;
        mix(a.active as u64 | (a.phase as u64) << 1);
        mix(a.since);
        mix(a.cached.iter().sum::<f64>().to_bits());
    }
}
