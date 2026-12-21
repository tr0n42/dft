//! The energy store: the energy storage ships' tanks and the five cells.
//!
//! Benjamin, 20 Dec 2026: "let's go back to energy storage ships but instead
//! of being in the swarm they cruise above it ... a procedural system for
//! growing these ships and a five part energy density system. Density works
//! like this: each level is unlocked and the energy stored is 2x the previous
//! one (multiplier also upgradeable). There are standard combustible cells,
//! fission cells, fusion cells, antimatter cells, and singularity jet cells
//! ... the energy storage ships take cells and suspend the energy in a fluid
//! ... density layers stack on one another logically like oil and water."
//!
//! The reserve is still one number (`Swarm::energy`, the grid's one store and
//! one delta: "the general rule for power is that it's a delta and storage").
//! This is what it is made of and where it is kept:
//!
//! - **Volume.** The ships' tanks, counted in segments. Each ship grows a
//!   segment at a time, from `new_segs` to its own most (`segs` in
//!   data/economy.toml, by its seed), and then a new ship is started.
//! - **Kinds.** A segment holds `seg_e` of combustible fluid; each kind up
//!   holds `density_mult` times the last in the same volume. The swarm packs
//!   new energy as the best kind it has unlocked ("cell density"); what is
//!   already in the tanks stays the kind it was packed as. Spending skims the
//!   lightest first (it floats on top), so a store can hold all five at once,
//!   the densest at the bottom. The density multiplier is the exception, on
//!   purpose: buying it compresses every kind above combustible already in
//!   the tanks (a refit of the cells' cores), so room appears at once.
//! - **Mass.** The fluid is energy suspended, not matter ("total sci-fi"):
//!   it weighs nothing on the books. A segment's mass (`seg_mass`) is its
//!   hull alone; matter is neither made nor lost by filling or spending.
//! - **Cap.** What is held, plus the room left filled with the best kind: the
//!   grid's `cap`.
//!
//! The ships, their cells and their fluid are drawn by the game
//! (game/src/eships.rs); none of it is tracked cell by cell.

pub const KINDS: usize = 5;
pub const KIND_NAMES: [&str; KINDS] = ["combustible", "fission", "fusion", "antimatter", "singularity jet"];

/// One energy storage ship: its seed (its design), its tank segments and the
/// most it grows to, and when it was started and last grew (ticks).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ship {
    pub seed: u64,
    pub segs: u32,
    pub max_segs: u32,
    pub built: u64,
    pub grown: u64,
}

/// The ships and what their tanks hold.
#[derive(Clone, Debug, Default)]
pub struct Store {
    /// Energy held, by kind (E).
    pub held: [f64; KINDS],
    pub ships: Vec<Ship>,
    /// Since when the store has been full with power waiting (ticks).
    pub full_since: u64,
}

fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Store {
    /// The `n`th ship's seed (the same every run: its design is its own).
    pub fn seed_for(n: usize) -> u64 {
        mix64(0xE5E5_0000 ^ n as u64)
    }

    /// The store the swarm arrives with: `ships` ships of `segs` segments.
    pub fn arrive(ships: u32, segs: u32, range: [u32; 2]) -> Store {
        let mut s = Store::default();
        for _ in 0..ships {
            s.start_ship(segs, range, 0);
        }
        s
    }

    /// A new ship of `segs` segments, growing to a most of its own in `range`.
    pub fn start_ship(&mut self, segs: u32, range: [u32; 2], tick: u64) {
        let seed = Self::seed_for(self.ships.len());
        let (lo, hi) = (range[0].min(range[1]), range[0].max(range[1]));
        let max_segs = (lo + (seed >> 17) as u32 % (hi - lo + 1)).max(segs);
        self.ships.push(Ship { seed, segs, max_segs, built: tick, grown: tick });
    }

    /// The tanks' volume (segments).
    pub fn volume(&self) -> f64 {
        self.ships.iter().map(|s| s.segs as f64).sum()
    }

    /// E a segment holds of kind `k`.
    pub fn per_seg(seg_e: f64, mult: f64, k: usize) -> f64 {
        seg_e * crate::noise::powi(mult, k as i32)
    }

    /// The volume in use (segments).
    pub fn used(&self, seg_e: f64, mult: f64) -> f64 {
        (0..KINDS).map(|k| self.held[k] / Self::per_seg(seg_e, mult, k).max(1e-9)).sum()
    }

    /// The room left (E), filled with kind `k`.
    pub fn room(&self, seg_e: f64, mult: f64, k: usize) -> f64 {
        (self.volume() - self.used(seg_e, mult)).max(0.0) * Self::per_seg(seg_e, mult, k)
    }

    /// What it would hold full, the room filled with kind `level` (E).
    pub fn cap(&self, seg_e: f64, mult: f64, level: usize) -> f64 {
        self.held.iter().sum::<f64>() + self.room(seg_e, mult, level)
    }

    /// Bring the kinds into line with the reserve `energy`: more than held
    /// came in as kind `level` (as far as it fits); less was spent from the
    /// lightest up. What doesn't fit the tanks (more than the room, or a
    /// rounding's worth poured off the top) is returned (E), for the caller
    /// to take off the reserve and book as waste.
    pub fn settle(&mut self, energy: f64, seg_e: f64, mult: f64, level: usize) -> f64 {
        let level = level.min(KINDS - 1);
        let held: f64 = self.held.iter().sum();
        let diff = energy.max(0.0) - held;
        let mut lost = 0.0;
        if diff > 0.0 {
            // (What doesn't fit never got in.)
            let fits = diff.min(self.room(seg_e, mult, level));
            self.held[level] += fits;
            lost += diff - fits;
        } else if diff < 0.0 {
            let mut take = -diff;
            for k in 0..KINDS {
                let t = take.min(self.held[k]);
                self.held[k] -= t;
                take -= t;
                if take <= 0.0 {
                    break;
                }
            }
        }
        let mut over = (self.used(seg_e, mult) - self.volume()).max(0.0);
        for k in 0..KINDS {
            if over <= 1e-12 {
                break;
            }
            let per = Self::per_seg(seg_e, mult, k);
            let t = (over * per).min(self.held[k]);
            self.held[k] -= t;
            lost += t;
            over -= t / per;
        }
        lost
    }

    /// Each kind's share of the tanks' volume (0-1), lightest first: what the
    /// game draws as layers.
    pub fn layers(&self, seg_e: f64, mult: f64) -> [f64; KINDS] {
        let v = self.volume().max(1e-9);
        let mut out = [0.0; KINDS];
        for k in 0..KINDS {
            out[k] = (self.held[k] / Self::per_seg(seg_e, mult, k).max(1e-9) / v).clamp(0.0, 1.0);
        }
        out
    }

    pub fn save(&self, o: &mut crate::save::W) {
        for &h in &self.held {
            o.f64(h);
        }
        o.u64(self.full_since);
        o.u32(self.ships.len() as u32);
        for s in &self.ships {
            o.u64(s.seed);
            o.u32(s.segs);
            o.u32(s.max_segs);
            o.u64(s.built);
            o.u64(s.grown);
        }
    }

    pub fn load(r: &mut crate::save::R) -> Result<Store, String> {
        let mut s = Store::default();
        for k in 0..KINDS {
            s.held[k] = r.f64()?;
        }
        s.full_since = r.u64()?;
        let n = r.u32()? as usize;
        for _ in 0..n {
            s.ships.push(Ship { seed: r.u64()?, segs: r.u32()?, max_segs: r.u32()?, built: r.u64()?, grown: r.u64()? });
        }
        Ok(s)
    }

    pub fn hash(&self, mix: &mut dyn FnMut(u64)) {
        for &h in &self.held {
            mix(h.to_bits());
        }
        mix(self.full_since);
        for s in &self.ships {
            mix(s.seed ^ (s.segs as u64) << 40 ^ s.grown.rotate_left(13));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_fill_at_the_best_kind_and_spend_the_lightest_first() {
        let mut s = Store::arrive(2, 5, [4, 9]);
        let (seg_e, mult) = (5000.0, 2.0);
        assert_eq!(s.cap(seg_e, mult, 0), 50_000.0);
        // 20,000 E of combustible: 4 segments of the 10.
        assert_eq!(s.settle(20_000.0, seg_e, mult, 0), 0.0);
        assert_eq!(s.held[0], 20_000.0);
        // Fission unlocked: the 6 segments left hold 2x as much.
        assert_eq!(s.cap(seg_e, mult, 1), 20_000.0 + 6.0 * 10_000.0);
        assert_eq!(s.settle(50_000.0, seg_e, mult, 1), 0.0);
        assert_eq!(s.held, [20_000.0, 30_000.0, 0.0, 0.0, 0.0]);
        // Spending skims the combustible first.
        s.settle(35_000.0, seg_e, mult, 1);
        assert_eq!(s.held, [5_000.0, 30_000.0, 0.0, 0.0, 0.0]);
        s.settle(10_000.0, seg_e, mult, 1);
        assert_eq!(s.held, [0.0, 10_000.0, 0.0, 0.0, 0.0]);
        // The fluid's volume never passes the tanks': past it, poured off.
        let full = s.cap(seg_e, mult, 4);
        assert_eq!(s.settle(full + 1000.0, seg_e, mult, 4), 1000.0);
        assert!((s.used(seg_e, mult) - s.volume()).abs() < 1e-9);
        let l = s.layers(seg_e, mult);
        assert!((l.iter().sum::<f64>() - 1.0).abs() < 1e-9 && l[1] == 0.1, "{l:?}");
    }

    #[test]
    fn each_ship_is_its_own_and_grows_to_its_own_most() {
        let s = Store::arrive(6, 2, [4, 9]);
        let seeds: std::collections::HashSet<u64> = s.ships.iter().map(|s| s.seed).collect();
        assert_eq!(seeds.len(), 6);
        assert!(s.ships.iter().all(|x| (4..=9).contains(&x.max_segs)));
        assert_eq!(Store::arrive(6, 2, [4, 9]).ships, s.ships, "seeds repeat");
    }
}
