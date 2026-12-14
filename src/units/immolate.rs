//! The mother swarm caught in a blast (Benjamin, 13 Dec: "if a blast or
//! something else engulfs the mother swarm too much, it can get immolated
//! and lose part of itself. if any stored material is lost in the way of
//! any matter-carrying ships or facilities, have it get destroyed, fall
//! apart, and distribute it's material on the ground below. The swarm
//! should then recoalesce, thinning itself a bit to re-establish coverage.")
//!
//! A blast's fireball engulfing part of the band burns that share of it:
//! the cutters resting there are wrecked (their scrap falls), and that
//! share of its own body is lost (it keeps its reach, thinner, until growth
//! makes it good: `Mother::lost_kg`). Its air blast tears apart the storage
//! drones over a wider stretch (a third of how far it blows machines away
//! on the ground, at least the fireball): the stockpile they held falls to
//! the ground below as whole cells of what the swarm has brought up, in
//! sight tumbling down, out of sight set on the ground under where they
//! were. The band is taken as holding its stockpile evenly along it.

use super::*;

/// Cells of fallen stockpile set down at most, a strike (the rest burns up
/// in the fireball: booked in `mother_harm`).
const SPILL_MOST: usize = 20_000;

/// The band sampled at this many points along it to find what a blast
/// reaches.
const SAMPLES: usize = 512;

/// A strike on the mother swarm, for the screen: where the blast was, how
/// far it tore storage apart and burnt the band, and when.
#[derive(Debug, Clone, Copy)]
pub struct MotherStrike {
    pub at: (f64, f64),
    pub wreck_m: f64,
    pub burn_m: f64,
    pub t: f64,
}

impl Sim {
    /// A blast of `kt` at `at`: its fireball reaching `fire_m`, its air
    /// blast tearing storage apart out to `wreck_m` (where its overpressure
    /// reaches STORAGE_WRECK_KPA). On a body with no air (no fireball, no
    /// air blast), its flash burns out to 50 m times the cube root of its
    /// kilotons (a bare charge's X-rays heating what they meet; about 230 m
    /// for 100 kt), and tears storage half as far again.
    pub(super) fn mother_struck(&mut self, at: (f64, f64), fire_m: f64, wreck_m: f64, kt: f64) {
        let (centre, half, r) = (self.mother.centre, self.mother.half, self.mother.radius);
        if half <= 0.0 || r <= 0.0 {
            return;
        }
        let (burn, wreck) = if self.has_air() {
            let burn = fire_m * 1.15;
            (burn, burn.max(wreck_m))
        } else {
            let burn = 50.0 * kt.max(0.0).cbrt();
            (burn, 1.5 * burn)
        };
        if wreck < 1.0 {
            return;
        }
        // (Far off the band: nothing to do.)
        let ra = at.0.hypot(at.1);
        if (ra - r).abs() > wreck {
            return;
        }
        let mut burnt: Vec<(f64, f64)> = Vec::new();
        let mut torn: Vec<(f64, f64)> = Vec::new();
        for k in 0..SAMPLES {
            let a = centre - half + 2.0 * half * (k as f64 + 0.5) / SAMPLES as f64;
            let p = (r * a.cos(), r * a.sin());
            let d = (p.0 - at.0).hypot(p.1 - at.1);
            if d < burn {
                burnt.push(p);
            }
            if d < wreck {
                torn.push(p);
            }
        }
        if torn.is_empty() {
            return;
        }
        let (fb, fw) = (burnt.len() as f64 / SAMPLES as f64, torn.len() as f64 / SAMPLES as f64);
        let salt = hash(self.tick, at.0 as i64, at.1 as i64, 0x1A40);
        // The cutters resting where it burns: wrecked, their scrap falling.
        let mut killed = 0u64;
        if !burnt.is_empty() {
            let want = (self.parked.len() as f64 * fb).round() as usize;
            let mut ids: Vec<u32> = self.parked.iter().copied().filter(|&id| self.drones[id as usize].alive).collect();
            // (Which ones: by hash, the same in any run.)
            ids.sort_unstable_by_key(|&id| hash(salt, id as i64, 0, 1));
            ids.truncate(want);
            for (k, id) in ids.into_iter().enumerate() {
                let p = burnt[k % burnt.len()];
                self.wreck_drone(id, p, (0.0, 0.0));
                killed += 1;
            }
            // Its own body there: lost, its reach kept.
            let lost = self.mother.grown_kg * fb;
            self.mother.grown_kg -= lost;
            self.mother.lost_kg += lost;
            self.mother_harm[3] += lost;
        }
        // The storage it tore apart: the stockpile there falls.
        let fell = self.spill_stock(fw, &torn, at, salt);
        self.mother_harm[0] += 1.0;
        self.mother_harm[1] += killed as f64;
        self.mother_strikes.push(MotherStrike { at, wreck_m: wreck, burn_m: burn, t: self.time() });
        let msg = format!("a blast engulfs the mother swarm: {:.0}% burnt, {:.0}% of its storage torn apart, {killed} resting cutters lost, {:.0} t of the stockpile falls", fb * 100.0, fw * 100.0, fell / 1000.0);
        eprintln!("{msg}");
        self.director_log_push(msg);
    }

    /// A share `f` of the stockpile, held where `torn` is, falls apart: whole
    /// cells of what the swarm has brought up (as it was brought), flung
    /// down and out from the blast at `at`; what makes no whole cell, and
    /// what passes SPILL_MOST, burns up. Returns the kg that fell.
    fn spill_stock(&mut self, f: f64, torn: &[(f64, f64)], at: (f64, f64), salt: u64) -> f64 {
        let lost = self.stock.total() * f;
        if lost <= 0.0 || torn.is_empty() {
            return 0.0;
        }
        for i in 0..self.stock.kg.len() {
            self.stock.kg[i] *= 1.0 - f;
            self.stock.refined[i] *= 1.0 - f;
        }
        let all: f64 = self.collected_mats.iter().sum();
        let mut cells: Vec<crate::materials::MatId> = Vec::new();
        let mut fell = 0.0;
        if all > 0.0 {
            for m in 0..self.collected_mats.len() {
                let share = lost * self.collected_mats[m] / all;
                let dens = self.world.planet.mats.get(m as crate::materials::MatId).density.max(1.0);
                let n = ((share / dens).floor() as usize).min(SPILL_MOST.saturating_sub(cells.len()));
                fell += n as f64 * dens;
                cells.extend(std::iter::repeat_n(m as crate::materials::MatId, n));
            }
        }
        self.mother_harm[2] += fell;
        self.mother_harm[3] += lost - fell;
        // Mixed, and spread along the torn stretch.
        let n = cells.len();
        for i in (1..n).rev() {
            let j = (crate::noise::unit(hash(salt, i as i64, n as i64, 0x5B21)) * (i + 1) as f64) as usize;
            cells.swap(i, j.min(i));
        }
        for (k, m) in cells.into_iter().enumerate() {
            let h = hash(salt, k as i64, 7, 0x5B22);
            let p = torn[(crate::noise::unit(h) * torn.len() as f64) as usize % torn.len()];
            let p = (p.0 + (crate::noise::unit(h ^ 0x11) - 0.5) * 30.0, p.1 + (crate::noise::unit(h ^ 0x22) - 0.5) * 30.0);
            // Down, and out from the blast.
            let l = p.0.hypot(p.1).max(1.0);
            let (ox, oy) = (p.0 - at.0, p.1 - at.1);
            let ol = ox.hypot(oy).max(1.0);
            let s = 10.0 + 25.0 * crate::noise::unit(h ^ 0x33);
            let v = (-p.0 / l * 15.0 + ox / ol * s, -p.1 / l * 15.0 + oy / ol * s);
            // (Never near the body's escape speed: on a small body it all
            // flew off into space rather than falling below.)
            let g = { let q = crate::bodies::pull(&self.world.planet, p.0, p.1); q.0.hypot(q.1) };
            let most = 0.4 * (2.0 * g * l).sqrt();
            let vs = v.0.hypot(v.1).max(1e-6);
            let v = if vs > most { (v.0 * most / vs, v.1 * most / vs) } else { v };
            if let Some(c) = self.bodies.fling(&mut self.world, p, m, v) {
                self.scrap_landed(c);
            }
        }
        fell
    }

    /// Strikes on the mother swarm since the last call (for the screen).
    pub fn take_mother_strikes(&mut self) -> Vec<MotherStrike> {
        std::mem::take(&mut self.mother_strikes)
    }
}
