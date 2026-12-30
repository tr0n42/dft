//! Abductors: tall three-legged walkers that catch animals alive in stasis
//! sacs (worth more than laser-cooked ones; each catch is counted for the
//! future menagerie). They walk on the forester's machinery (forester.rs,
//! `Walker` with kind `Unit::Abductor`: dropping, unfolding, striding,
//! leaping); what is theirs is here: where to go, the hunt, and what a sac
//! of live animals is worth when the couriers carry it up.
//!
//! Placeholder behaviour for testing on the Dev planet's placeholder animals
//! (src/fauna.rs): stride to a herd, chase the nearest animal, snatch it
//! when in reach (its herd panics and runs), and drop full sacs for the
//! couriers. Only ordered while there are animals.
//!
//! Unit file: the abductor's own behaviour goes here as it is built.

use super::*;
use crate::production::Unit;

/// Flesh, for the books: roughly a mammal's make-up by mass.
const FLESH: [(&str, f64); 8] = [("O", 0.65), ("C", 0.18), ("H", 0.10), ("N", 0.03), ("Ca", 0.015), ("P", 0.01), ("K", 0.004), ("S", 0.011)];

impl Sim {
    /// The abductor's numbers as they stand in this run: the economy's (Elite's already in them)
    /// times the run tree's factors from its sheet's branch (data/hulls/abductor.toml,
    /// `abductor_<number>`); 1 each until researched. Its legs, life and flight are the walkers'
    /// (forester.rs `walker_spec`).
    pub(super) fn abductor_spec(&self) -> crate::economy::AbductorSpec {
        let mut s = self.eco.units.abductor.clone();
        let m = |k: &str| self.rmult(&format!("abductor_{k}"));
        s.reach_m *= m("reach_m");
        s.chase_m *= m("chase_m");
        s.chase_speed *= m("chase_speed");
        s.bag_kg *= m("bag_kg");
        s.live_multiplier *= m("live_multiplier");
        s.laser_m *= m("laser_m");
        s.laser_every_s *= m("laser_every_s");
        s.hp *= m("hp");
        s
    }

    /// Where to send an abductor at direction `from`: the nearest animal no
    /// other abductor is after (or the nearest of all).
    pub(super) fn abductor_goal(&self, from: f64, me: u32) -> Option<f64> {
        let r = self.world.planet.radius;
        let busy = |a: f64| self.units.walkers.iter().any(|w| w.kind == Unit::Abductor && w.id != me && ang_dist(w.goal_a, a) * r < 150.0);
        // Launched (me = 0): where the fauna is thickest, anywhere (it flies
        // there); on the ground: the nearest animal no other abductor is after.
        if me == 0 {
            let angs: Vec<f64> = self.fauna.animals.iter().map(|an| an.pos.1.atan2(an.pos.0)).collect();
            // Built by the swarm (its hull sheet): a herd's worth falls with the flight to it (a
            // minute's flight halves it), as the forester's stands do.
            let near = self.hull_on("abductor");
            let speed = if near { self.walker_spec(Unit::Abductor).fly_speed } else { 1.0 };
            let mut best: Option<(f64, f64)> = None;
            for &a in &angs {
                if busy(a) {
                    continue;
                }
                let mut n = angs.iter().filter(|&&b| ang_dist(a, b) * r < 200.0).count() as f64;
                if near {
                    n /= 1.0 + self.walker_fly_s(a, speed) / 60.0;
                }
                if best.is_none_or(|b| n > b.1) {
                    best = Some((a, n));
                }
            }
            if let Some(b) = best {
                return Some(b.0);
            }
        }
        let near = |free: bool| {
            self.fauna.animals.iter().map(|an| an.pos.1.atan2(an.pos.0)).filter(|&a| !free || !busy(a)).min_by(|x, y| ang_dist(*x, from).total_cmp(&ang_dist(*y, from)))
        };
        near(true).or_else(|| near(false))
    }

    /// Its laser (Benjamin, 25 Nov: it never starts fires; it bursts fauna
    /// into gore and biomass): an animal that spits at machines, or one
    /// running from it out of its palps' reach, within `laser_m`. The
    /// burst's biomass is credited as the cutters scoop it up; the gore is
    /// drawn by the game. Returns whether it fired.
    pub(super) fn abductor_laser(&mut self, w: &mut Walker, runners: bool) -> bool {
        let spec = self.abductor_spec();
        // (Its laser recharges between shots.)
        let gap = if runners { spec.laser_every_s * 1.5 } else { spec.laser_every_s };
        if w.laser_at > 0 && self.tick.saturating_sub(w.laser_at) < self.ticks(gap) {
            return false;
        }
        let a = w.pos.1.atan2(w.pos.0);
        let r = len(w.pos).max(1.0);
        let along = |an: &Animal| ang_dist(an.pos.1.atan2(an.pos.0), a) * r;
        let pick = self
            .fauna
            .animals
            .iter()
            .enumerate()
            .filter(|(_, an)| (an.ranged || (runners && an.state == AnimalState::Flee && along(an) > spec.reach_m)) && along(an) <= spec.laser_m)
            .min_by(|x, y| (!x.1.ranged, along(x.1)).partial_cmp(&(!y.1.ranged, along(y.1))).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i, _)| i);
        let Some(i) = pick else { return false };
        let an = self.fauna.animals.remove(i);
        self.fauna.alarms.push((an.herd, an.pos));
        self.fauna.burst += 1;
        self.fauna.burst_kg += an.kg;
        w.laser_from = (w.pos.0 + unit_of(w.pos).0 * w.lift, w.pos.1 + unit_of(w.pos).1 * w.lift);
        w.laser = an.pos;
        w.laser_at = self.tick;
        // Biomass, scooped up by the cutters.
        let comp: std::collections::BTreeMap<String, f64> = FLESH.iter().map(|(e, k)| (e.to_string(), *k)).collect();
        self.stock.add_composition(&self.world.planet.mats.elements, &comp, an.kg);
        self.mass += an.kg;
        self.delivered_credited += an.kg;
        self.window_mined += an.kg;
        if self.gore.len() < 64 {
            self.gore.push((an.pos.0, an.pos.1, an.kg as f32));
        }
        true
    }

    /// A second of an abductor's hunt where it stands: snatch the nearest
    /// animal if in reach, else run it down, else stride to another herd.
    pub(super) fn abductor_hunt(&mut self, w: &mut Walker) {
        let spec = self.abductor_spec();
        let a = w.pos.1.atan2(w.pos.0);
        let r = len(w.pos).max(1.0);
        // Spitters first: its laser. Then whatever its palps can reach,
        // snatched alive; runners out of reach get the laser now and then.
        if self.abductor_laser(w, false) {
            return;
        }
        if self.nearest_animal(w.pos).is_none_or(|(_, d)| d > spec.reach_m) && self.abductor_laser(w, true) {
            return;
        }
        match self.nearest_animal(w.pos) {
            None => self.walker_go_or_retire(w, None),
            Some((i, d)) if d <= spec.reach_m => {
                // Into a stasis sac, alive.
                let p = self.fauna.animals[i].pos;
                let kg = self.catch_animal(i);
                w.bag += kg;
                w.taken_kg += kg;
                w.claw = p;
                w.cut_at = self.tick;
                if w.bag >= spec.bag_kg {
                    self.drop_bag(w);
                }
            }
            Some((i, d)) if d > spec.chase_m => {
                // Too far to run down: stride (and leap) toward it, unless a
                // new abductor would get there sooner.
                let p = self.fauna.animals[i].pos;
                let next = self.abductor_goal(a, w.id).unwrap_or(p.1.atan2(p.0));
                self.walker_go_or_retire(w, Some(next));
            }
            Some((i, d)) => {
                let p = self.fauna.animals[i].pos;
                let target = p.1.atan2(p.0);
                let mut da = target - a;
                while da > std::f64::consts::PI {
                    da -= std::f64::consts::TAU;
                }
                while da < -std::f64::consts::PI {
                    da += std::f64::consts::TAU;
                }
                w.facing = if da >= 0.0 { 1.0 } else { -1.0 };
                let step = spec.chase_speed.min(d - spec.reach_m * 0.5).max(0.0);
                let na = a + w.facing * step / r;
                let g = self.ground_at(na, true);
                w.pos = (na.cos() * g, na.sin() * g);
                w.goal_a = target;
            }
        }
    }

    /// A sac of live animals reaches the mother swarm: credit it, worth
    /// `live_multiplier` times its mass (1 since 25 Nov: a live catch is
    /// worth its mass).
    pub(super) fn credit_live(&mut self, kg: f64) {
        let comp: std::collections::BTreeMap<String, f64> = FLESH.iter().map(|(e, k)| (e.to_string(), *k)).collect();
        self.stock.add_composition(&self.world.planet.mats.elements, &comp, kg);
        let credited = kg * self.abductor_spec().live_multiplier.max(1.0);
        self.mass += credited;
        self.delivered_credited += credited;
        self.window_mined += kg;
    }
}
