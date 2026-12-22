//! The furnace ship (Benjamin, 22 Dec 2026: "I don't think the asteroid is large enough for an
//! accumulator, so we won't drop one of those. We'll have to have some native amount of power
//! generation in the swarm itself. Build a furnace module that will sit on top of a small fuel
//! storage ship that can burn the fuel it has to create enough power to feed the swarm").
//!
//! It comes with the swarm, its hold the fuel bunker (`accumulator.bunker_kg`, filled at the
//! start with `accumulator.start_fuel`, then fed from deliveries and the stockpile as for an
//! Accumulator: `tithe_fuel`, `feed_bunker`). Each tick it burns up to `furnace.burn_kg_per_s`
//! of the best fuel there with its oxygen, at its device's yield (the Accumulator's furnace,
//! `furnace.tier`), as far as the reserve has room. The run tree's energy branch raises its burn
//! (`furnace.burn`) and its yield (`furnace.yield`). `[furnace]` in the economy; on in the
//! tutorials (data/scenarios), where no Accumulator is let go (`accumulator.drop`).

use super::*;

/// What the furnace did, for the books and the picture.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// Fuel and oxygen burnt since the start (kg) and energy made (E).
    pub burnt_kg: f64,
    pub made_e: f64,
    /// Its draw this tick, a share of full (0 with no room or no fuel).
    pub draw: f64,
    /// The element it burns now.
    pub el: u16,
    /// When it last burnt (tick): it burns for the time since (its tick runs every few).
    pub last: u64,
}

impl Sim {
    /// Whether anything burns the fuel bunker: an Accumulator, or the furnace ship.
    pub(crate) fn burners(&self) -> bool {
        !self.accumulators.is_empty() || (self.eco.furnace.enabled && self.eco.accumulator.enabled)
    }

    /// A tick of the furnace ship's burn.
    pub(crate) fn furnace_work(&mut self) {
        let f = &self.eco.furnace;
        if !f.enabled || !self.eco.accumulator.enabled || self.exit.phase >= exit::Phase::Depart {
            return;
        }
        let dt = (self.tick.saturating_sub(self.furnace.last)) as f64 * self.eco.tick_s;
        self.furnace.last = self.tick;
        let (tier, want) = (f.tier, f.burn_kg_per_s * self.rmult("furnace.burn") * dt);
        let room = (self.grid.cap - self.energy).max(0.0);
        self.furnace.draw = 0.0;
        if room <= 0.0 || want <= 0.0 {
            return;
        }
        let Some((el, fuel, oxy, e)) = self.best_fuel(tier, want) else { return };
        let per_kg = e * self.rmult("furnace.yield") / (fuel + oxy).max(1e-9);
        let share = if per_kg > 0.0 { (room / (per_kg * (fuel + oxy))).min(1.0) } else { 0.0 };
        let oi = self.world.planet.mats.elements.index("O");
        let mut got = 0.0;
        for (i, kg) in [(Some(el), fuel * share), (oi, oxy * share)] {
            if let Some(i) = i {
                let t = kg.min(self.fuel_bunker[i]);
                self.fuel_bunker[i] -= t;
                got += t;
            }
        }
        if got > 0.0 {
            self.make_energy(crate::energy::Source::Furnace, got * per_kg);
            self.furnace.burnt_kg += got;
            self.furnace.made_e += got * per_kg;
            self.furnace.draw = got / want;
            self.furnace.el = el as u16;
        }
    }

    /// Whether the furnace is held back for room (one second of its burn would overflow the
    /// reserve, with fuel there): the energy ships' cue to grow.
    pub(crate) fn furnace_full(&self) -> bool {
        let f = &self.eco.furnace;
        if !f.enabled || !self.eco.accumulator.enabled {
            return false;
        }
        let room = (self.grid.cap - self.energy).max(0.0);
        self.best_fuel(f.tier, f.burn_kg_per_s * self.rmult("furnace.burn")).is_some_and(|(_, _, _, e)| e * self.rmult("furnace.yield") > room)
    }

    pub(super) fn furnace_save(&self, o: &mut crate::save::W) {
        o.f64(self.furnace.burnt_kg);
        o.f64(self.furnace.made_e);
        o.u64(self.furnace.last);
    }

    pub(super) fn furnace_load(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        self.furnace.burnt_kg = r.f64()?;
        self.furnace.made_e = r.f64()?;
        self.furnace.last = r.u64()?;
        Ok(())
    }
}
