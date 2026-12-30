//! Hulls built in a run (Benjamin, 30 Dec 2026: "configure all units as you see fit. make them
//! all usable in your sims and allow a full set of upgrades to be applied to each").
//!
//! Every hull has a sheet, data/hulls/<kind>.toml (economy.rs `HullSpec`, merged in under
//! `hulls.<kind>` before the scenario and the master swarm's upgrades). The meta tree switches it
//! on (`enabled`), makes it Elite (`elite`) and opens its run-tree branch (`research`, the sheet's
//! `line`s). Switched on, the swarm builds it itself, once a second here: while there is work for
//! it (`hull_useful`) and fewer are out than it wants (`keep`, one more each `per_cutters`
//! cutters), it pays `kg` from its mass and `e` from its store and the hull comes out `build_s`
//! later, over the busiest flock. Nothing comes from nowhere: a hull leaves the mother swarm.
//!
//! Which hulls go this way: the rigs (units/rigs.rs: tiller, fracker, express couriers, dowser,
//! tender, siphon, Helios flock, Maw) and the old specialists (sapper, tunneler, heat sink,
//! forester, abductor), which the Universal Drone Replicator's bays built before (and still do
//! where an economy has them). The lottery's own (phage, shepherd, eater, necromancer) have no
//! sheet: the lottery isn't played through here (Benjamin, 30 Dec: "The lottery function should
//! not be tested now ... nothing should directly depend on it"). Cutters, haulers, cargo, energy
//! and furnace ships have sheets for their branches and unlocks but are built as before.
//!
//! A hull's numbers are its own file's: `knob("<kind>_<number>", default)` reads a number the
//! live tuning may move (data/tune.toml) times the run tree's factor of the same name, so a
//! branch level `mult = { "tiller_rate" = 1.3 }` makes tillers crunch 30% faster.

use super::*;
use crate::production::Unit;

/// What a hull is, for building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Built {
    Rig(RigKind),
    Special(Unit),
}

impl Built {
    pub fn parse(kind: &str) -> Option<Built> {
        match kind {
            "sapper" => Some(Built::Special(Unit::Sapper)),
            "tunneler" => Some(Built::Special(Unit::Tunneler)),
            "heatsink" => Some(Built::Special(Unit::HeatSink)),
            "forester" => Some(Built::Special(Unit::Forester)),
            "abductor" => Some(Built::Special(Unit::Abductor)),
            _ => RigKind::ALL.into_iter().find(|k| k.name() == kind && k.tiered()).map(Built::Rig),
        }
    }

    fn hull(self) -> Option<Hull> {
        match self {
            Built::Special(Unit::Sapper) => Some(Hull::Sapper),
            Built::Special(Unit::Tunneler) => Some(Hull::Tunneler),
            Built::Special(Unit::HeatSink) => Some(Hull::HeatSink),
            Built::Special(Unit::Forester) => Some(Hull::Forester),
            Built::Special(Unit::Abductor) => Some(Hull::Abductor),
            _ => None,
        }
    }
}

/// A hull being made: its kind, when it is done (tick).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HullOrder {
    pub kind: String,
    pub due: u64,
}

/// What the hulls built in a run have cost and done, for reports.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HullBook {
    /// Built, by kind.
    pub built: std::collections::BTreeMap<String, u32>,
    /// Spent on them (kg, E), by kind.
    pub spent: std::collections::BTreeMap<String, (f64, f64)>,
    /// Seconds a kind wanted building but the swarm couldn't pay (kg short, E short).
    pub short_s: std::collections::BTreeMap<String, (f64, f64)>,
}

impl Sim {
    /// A number of a hull's: the live tuning's (data/tune.toml, else `default`) times the run
    /// tree's factor of the same name.
    pub(crate) fn knob(&self, key: &str, default: f64) -> f64 {
        self.world.tune.get(key, default) * self.rmult(key)
    }

    /// A hull's sheet, if the economy has one.
    pub fn hull_spec(&self, kind: &str) -> Option<&crate::economy::HullSpec> {
        self.eco.hulls.get(kind)
    }

    /// Whether the swarm builds this hull (its meta unlock).
    pub fn hull_on(&self, kind: &str) -> bool {
        self.eco.hulls.get(kind).is_some_and(|h| h.enabled)
    }

    /// How many of a hull are out now (any kind with a sheet; cutters and haulers too).
    pub fn hull_count(&self, kind: &str) -> usize {
        match kind {
            "cutter" | "cutters" => self.harvesters_alive() as usize,
            "hauler" | "haulers" => self.haulers.iter().filter(|h| h.alive).count(),
            "cargo" => if self.eco.storage.enabled { self.cargo_ships.len() } else { 0 },
            "energy" => self.store.ships.len(),
            "furnace" => usize::from(self.eco.furnace.enabled && self.eco.accumulator.enabled),
            "accumulator" => self.accumulators.len(),
            _ => match Built::parse(kind) {
                Some(Built::Rig(k)) => self.units.rigs.iter().filter(|r| r.kind == Some(k) && !r.done).count(),
                Some(Built::Special(u)) => self.units.count(u),
                None => 0,
            },
        }
    }

    /// Whether a hull has anything to do now (its own file says, for a rig).
    fn hull_useful(&mut self, b: Built) -> bool {
        match b {
            Built::Rig(k) => {
                if self.live_sites().is_empty() {
                    return false;
                }
                match k {
                    RigKind::Tiller => self.tiller_useful(),
                    RigKind::Fracker => self.fracker_useful(),
                    RigKind::Express => self.express_useful(),
                    RigKind::Dowser => self.dowser_useful(),
                    RigKind::Tender => self.tender_useful(),
                    RigKind::Siphon => self.siphon_useful(),
                    RigKind::Helios => self.helios_useful(),
                    RigKind::Maw => self.maw_useful(),
                    _ => false,
                }
            }
            Built::Special(u) => {
                if !self.skills.useful(u) || self.live_sites().is_empty() {
                    return false;
                }
                // (The director's own reckoning of how many it wants, at least one while it
                // says any.)
                self.free_drones.is_some() || self.hull_special_want(u) > 0
            }
        }
    }

    /// How many of a specialist the director wants now, as with the replicator's bays (a sapper
    /// only while a flock is stalled, a heat sink only with magma to cool...). The parts aren't
    /// asked for: the hull's sheet pays for it.
    fn hull_special_want(&mut self, u: Unit) -> usize {
        match u {
            Unit::Sapper => {
                let gap = self.eco.units.sapper.order_gap_s.max(1.0);
                if self.eco.units.sapper.stall_ratio > 0.0 && self.stalled_sites().is_empty() && self.far_stalled().is_empty() {
                    0
                } else if self.tick < self.units.next_sapper_tick {
                    0
                } else {
                    self.units.next_sapper_tick = self.tick + self.ticks(gap);
                    1
                }
            }
            Unit::Tunneler => usize::from(self.units.opener_work),
            // (Those at work, and work waiting: counting every bot out, one idle bot asked for a
            // spare that could never launch, paid for and parked (the deep agent, 30 Dec).)
            Unit::HeatSink => self.units.bots.iter().filter(|b| b.idle_s <= 0.0).count() + self.heat_work_waiting() + usize::from(!self.units.molten.is_empty()),
            Unit::Forester => usize::from(!self.units.flora.is_empty()),
            Unit::Abductor => usize::from(!self.fauna.animals.is_empty()),
            _ => 0,
        }
    }

    /// How many of a hull it wants out: `keep`, or one more each `per_cutters` cutters up to it.
    fn hull_want(&self, h: &crate::economy::HullSpec) -> usize {
        let keep = h.keep.max(1) as usize;
        if h.per_cutters > 0.0 {
            ((self.harvesters_alive() as f64 / h.per_cutters).floor() as usize).clamp(1, keep)
        } else {
            keep
        }
    }

    /// At the start of a run: the Elite hulls in their tier.
    pub(crate) fn hulls_begin(&mut self) {
        let elite: Vec<Hull> = self.eco.hulls.iter().filter(|(_, h)| h.enabled && h.elite).filter_map(|(k, _)| Built::parse(k).and_then(|b| b.hull()).or(if k == "haulers" { Some(Hull::Hauler) } else { None })).collect();
        for h in elite {
            self.set_hull_tier(h, Tier::Elite);
        }
    }

    /// Once a second: hulls made, and new ones begun while wanted.
    pub(crate) fn hulls_work(&mut self) {
        if self.eco.hulls.is_empty() || self.arrival_holds() || self.exiting() {
            return;
        }
        // Those done leave the mother swarm.
        let mut k = 0;
        while k < self.units.hull_orders.len() {
            if self.units.hull_orders[k].due > self.tick {
                k += 1;
                continue;
            }
            let kind = self.units.hull_orders[k].kind.clone();
            if self.hull_launch(&kind) {
                self.units.hull_orders.remove(k);
                *self.units.hull_book.built.entry(kind.clone()).or_default() += 1;
                self.director_log_push(format!("the swarm finishes a {kind}"));
            } else {
                // (Nowhere to go yet: it waits in the mother swarm.)
                k += 1;
            }
        }
        let kinds: Vec<(String, crate::economy::HullSpec)> = self.eco.hulls.iter().filter(|(_, h)| h.enabled && (h.kg > 0.0 || h.e > 0.0)).map(|(k, h)| (k.clone(), h.clone())).collect();
        let t_min = self.time() / 60.0;
        for (kind, h) in kinds {
            let Some(b) = Built::parse(&kind) else { continue };
            if t_min < h.after_min {
                continue;
            }
            let on_order = self.units.hull_orders.iter().filter(|o| o.kind == kind).count();
            if self.hull_count(&kind) + on_order >= self.hull_want(&h) || !self.hull_useful(b) {
                continue;
            }
            let kg = h.kg;
            let e = h.e;
            let e_free = (self.energy - self.energy_floor()).max(0.0);
            if self.mass < kg || e_free < e {
                let s = self.units.hull_book.short_s.entry(kind.clone()).or_default();
                if self.mass < kg {
                    s.0 += 1.0;
                }
                if e_free < e {
                    s.1 += 1.0;
                }
                continue;
            }
            self.mass -= kg;
            self.spent_mass += kg;
            if e > 0.0 {
                self.spend_energy(crate::energy::Use::Units, e);
            }
            let sp = self.units.hull_book.spent.entry(kind.clone()).or_default();
            sp.0 += kg;
            sp.1 += e;
            let due = self.tick + self.ticks(h.build_s.max(0.0));
            self.units.hull_orders.push(HullOrder { kind: kind.clone(), due });
        }
    }

    /// A hull made leaves the mother swarm for its work; false if it has nowhere to go yet.
    fn hull_launch(&mut self, kind: &str) -> bool {
        let elite = self.eco.hulls.get(kind).is_some_and(|h| h.elite);
        match Built::parse(kind) {
            Some(Built::Rig(k)) => self.spawn_rig(k, if elite { Tier::Elite } else { Tier::Normal }, None).is_ok(),
            Some(Built::Special(u)) => {
                let before = self.units.count(u);
                // (Paid for by its sheet: it takes nothing more of the swarm's parts or charges.)
                self.units.summoning = true;
                let made = self.summon_launch(u).is_ok();
                self.units.summoning = false;
                made && self.units.count(u) > before
            }
            None => true,
        }
    }

    /// The hulls' book, for reports.
    pub fn hull_book(&self) -> &HullBook {
        &self.units.hull_book
    }

    /// Whether research on a hull's own knobs (`<kind>_...`) does anything yet: one is out, on
    /// order, or has been built this run. Until then its branch draws nothing (all seven unit
    /// agents, 30 Dec: an open branch with no hull cost tutorial 0's core 0:37 to 3:15).
    /// None for a key that names no hull.
    pub(crate) fn hull_research_live(&self, key: &str) -> Option<bool> {
        let kind = key.split('_').next()?;
        if kind.len() == key.len() || !self.eco.hulls.contains_key(kind) {
            return None;
        }
        Some(self.hull_count(kind) > 0 || self.units.hull_orders.iter().any(|o| o.kind == kind) || self.units.hull_book.built.get(kind).copied().unwrap_or(0) > 0)
    }

    /// The hulls being made (kind, seconds left).
    pub fn hull_orders(&self) -> Vec<(String, f64)> {
        self.units.hull_orders.iter().map(|o| (o.kind.clone(), o.due.saturating_sub(self.tick) as f64 * self.eco.tick_s)).collect()
    }

    /// What the rigs out now have done (kind, kg worked, kg thrown, cutters harmed), summed by kind.
    pub fn rig_work(&self) -> std::collections::BTreeMap<String, (f64, f64, u32)> {
        let mut m: std::collections::BTreeMap<String, (f64, f64, u32)> = std::collections::BTreeMap::new();
        for r in &self.units.rigs {
            let e = m.entry(r.kind().name().to_string()).or_default();
            e.0 += r.worked_kg;
            e.1 += r.thrown_kg;
            e.2 += r.harmed;
        }
        m
    }

    /// The old specialists' totals, for reports (name, value).
    pub fn specialist_report(&self) -> Vec<(&'static str, f64)> {
        let u = &self.units;
        vec![
            ("sapper blasts", u.blasts as f64),
            ("cells cracked", u.cracked as f64),
            ("blast kills", u.blast_kills as f64),
            ("magma capped", u.caps as f64),
            ("tunneler blasts", u.tunneler_blasts as f64),
            ("frozen t", u.frozen_kg / 1000.0),
            ("passages", u.passages as f64),
            ("plants t", u.harvested_kg / 1000.0),
            ("fires", u.fires as f64),
        ]
    }
}
