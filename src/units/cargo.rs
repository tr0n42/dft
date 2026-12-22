//! Cargo ships as the swarm's storage (Benjamin, 22 Dec 2026: the storage ships are one of the
//! tutorial's four upgrade trees). What the swarm holds (`mass`) can't pass what its cargo
//! ships hold: full, haulers wait over the mother swarm to unload (hauler.rs). A new ship is
//! built when the holds pass `storage.build_at` full, its hull paid from what they hold. The
//! run tree's cargo branch raises a ship's hold (`cargo.hold`), cheapens hulls (`cargo.hull`)
//! and speeds unloading (`cargo.unload`, hauler.rs). Off (`storage.enabled`): no limit.

use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CargoShip {
    /// What it holds (kg, before the run tree's factor).
    pub cap_kg: f64,
    /// When it was built (tick).
    pub built: u64,
}

impl Sim {
    /// What the cargo ships hold in all (kg); unlimited with storage off.
    pub fn storage_cap(&self) -> f64 {
        if !self.eco.storage.enabled {
            return f64::INFINITY;
        }
        self.cargo_ships.iter().map(|s| s.cap_kg).sum::<f64>() * self.rmult("cargo.hold")
    }

    /// Whether the holds are full (haulers wait to unload).
    pub(crate) fn storage_full(&self) -> bool {
        self.eco.storage.enabled && self.mass >= self.storage_cap()
    }

    /// The first ships, at the start.
    pub(crate) fn cargo_begin(&mut self) {
        let s = &self.eco.storage;
        if !s.enabled {
            return;
        }
        self.cargo_ships = (0..s.start_ships.max(1)).map(|_| CargoShip { cap_kg: s.ship_kg, built: 0 }).collect();
    }

    /// Once a second: a new ship when the holds near full. Its energy is put by a little at a
    /// time while they fill (a tenth of it a second, before building takes its share), so a
    /// swarm spending every joule on cutters still builds one: asked for at once, it never
    /// was, and the haulers waited over full holds for the rest of the run.
    pub(crate) fn cargo_work(&mut self) {
        let s = self.eco.storage.clone();
        if !s.enabled || self.arrival_holds() || self.exiting() || self.cargo_ships.len() as u32 >= s.max_ships {
            return;
        }
        let hull = s.hull_kg * self.rmult("cargo.hull");
        let e = s.hull_e * self.rmult("cargo.hull");
        if self.mass < s.build_at * self.storage_cap() || self.mass < hull {
            return;
        }
        if self.cargo_paid_e < e {
            let put = (e / 10.0).min(e - self.cargo_paid_e).min((self.energy - self.energy_floor()).max(0.0));
            if put > 0.0 {
                self.spend_energy(crate::energy::Use::Units, put);
                self.cargo_paid_e += put;
            }
        }
        if self.cargo_paid_e >= e - 1e-6 {
            self.cargo_paid_e = 0.0;
            self.mass -= hull;
            self.spent_mass += hull;
            self.cargo_ships.push(CargoShip { cap_kg: s.ship_kg, built: self.tick });
            let n = self.cargo_ships.len();
            self.director_log_push(format!("the holds are full: cargo ship {n} built"));
        }
    }

    pub(super) fn cargo_save(&self, o: &mut crate::save::W) {
        o.f64(self.cargo_paid_e);
        o.u32(self.cargo_ships.len() as u32);
        for s in &self.cargo_ships {
            o.f64(s.cap_kg);
            o.u64(s.built);
        }
    }

    pub(super) fn cargo_load(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        self.cargo_paid_e = r.f64()?;
        let n = r.u32()? as usize;
        self.cargo_ships = (0..n).map(|_| Ok(CargoShip { cap_kg: r.f64()?, built: r.u64()? })).collect::<Result<_, String>>()?;
        Ok(())
    }
}
