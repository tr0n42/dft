//! The core, the run's prize (Benjamin, 22 Dec 2026: "The end goal is to harvest the small core
//! which will act as a meta currency"). The body's core (src/cores.rs) is a disc of cells at its
//! middle; it is harvested once no solid cell is left in it. With `launch.at_core` (the
//! tutorials) the run ends there: the swarm launches with the core aboard, and not before.

use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// "Iron core".
    pub name: String,
    /// Its cells, how many there were and how many are left.
    pub cells: Vec<(i64, i64)>,
    pub total: u32,
    pub left: u32,
    /// Its mass (kg) and its worth in meta currency.
    pub mass_kg: f64,
    pub value: f64,
    /// When it was harvested (s).
    pub harvested_at: Option<f64>,
    /// The run's highs, for its record (src/master.rs): cutters at work, cargo ships and energy
    /// barges at once.
    pub peak: [u64; 3],
}

/// The core, for the screen.
#[derive(Clone, Debug)]
pub struct PrizeView {
    pub name: String,
    pub total: u32,
    pub left: u32,
    pub mass_kg: f64,
    pub value: f64,
    pub harvested_at: Option<f64>,
    pub radius_m: f64,
}

impl Sim {
    /// Whether cell c still holds something of the core (anything but vacuum, gas or liquid).
    fn prize_solid(&self, c: (i64, i64)) -> bool {
        let m = self.world.material(c.0, c.1);
        m != VACUUM && !matches!(self.world.planet.mats.get(m).state, crate::materials::State::Gas | crate::materials::State::Liquid)
    }

    pub(crate) fn prize_begin(&mut self) {
        let Some(core) = self.world.planet.core.clone() else { return };
        let cells: Vec<(i64, i64)> = core.cells().into_iter().filter(|&c| self.prize_solid(c)).collect();
        let mass_kg: f64 = cells.iter().map(|&(x, y)| self.world.planet.mats.get(self.world.material(x, y)).density).sum();
        let value = mass_kg / 1000.0 * core.value_per_t * core.purity;
        let n = cells.len() as u32;
        self.prize = Some(State { name: core.name.clone(), cells, total: n, left: n, mass_kg, value, harvested_at: None, peak: [0; 3] });
    }

    /// Once a second: what is left of it; harvested, and the launch with it.
    pub(crate) fn prize_work(&mut self) {
        if self.prize.is_none() {
            return;
        }
        let now = [self.slot_count() + self.drone_count() as u64, self.cargo_ships.len() as u64, self.store.ships.len() as u64];
        let p = self.prize.as_mut().unwrap();
        for (k, n) in now.into_iter().enumerate() {
            p.peak[k] = p.peak[k].max(n);
        }
        let p = self.prize.as_ref().unwrap();
        if p.harvested_at.is_some() {
            return;
        }
        let left = p.cells.iter().filter(|&&c| self.prize_solid(c)).count() as u32;
        let t = self.time();
        let p = self.prize.as_mut().unwrap();
        p.left = left;
        if left > 0 {
            return;
        }
        p.harvested_at = Some(t);
        let name = p.name.clone();
        self.director_log_push(format!("the {} is harvested", name.to_lowercase()));
        // (The run then ends with the exit: units/exit.rs.)
        if self.eco.launch.at_core && self.launched_at.is_none() {
            self.ready_at.get_or_insert(t);
            self.exit_begin();
        }
    }

    pub fn prize_view(&self) -> Option<PrizeView> {
        let p = self.prize.as_ref()?;
        Some(PrizeView { name: p.name.clone(), total: p.total, left: p.left, mass_kg: p.mass_kg, value: p.value, harvested_at: p.harvested_at, radius_m: self.world.planet.core.as_ref().map_or(0.0, |c| c.radius_m) })
    }

    pub(super) fn prize_save(&self, o: &mut crate::save::W) {
        match &self.prize {
            None => o.u8(0),
            Some(p) => {
                o.u8(1);
                o.u32(p.left);
                o.f64(p.harvested_at.unwrap_or(-1.0));
                for v in p.peak {
                    o.u64(v);
                }
            }
        }
    }

    /// (Its cells and worth are made again from the body; only what changed is saved.)
    pub(super) fn prize_load(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        if r.u8()? == 1 {
            let (left, h) = (r.u32()?, r.f64()?);
            let peak = [r.u64()?, r.u64()?, r.u64()?];
            if let Some(core) = self.world.planet.core.clone() {
                let cells = core.cells();
                let mass_kg: f64 = cells.iter().map(|&(x, y)| self.world.planet.mats.get(self.world.planet.material(x, y)).density).sum();
                let n = cells.iter().filter(|&&(x, y)| self.world.planet.material(x, y) != VACUUM).count() as u32;
                let cells: Vec<(i64, i64)> = cells.into_iter().filter(|&(x, y)| self.world.planet.material(x, y) != VACUUM).collect();
                self.prize = Some(State { name: core.name.clone(), cells, total: n, left, mass_kg, value: mass_kg / 1000.0 * core.value_per_t * core.purity, harvested_at: (h >= 0.0).then_some(h), peak });
            }
        }
        Ok(())
    }
}
