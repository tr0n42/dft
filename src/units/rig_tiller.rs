//! The tiller (Benjamin, 28 Dec: "Works its way along the surface, preferring
//! harder ground, crunching up the nearby material into easily collectible
//! loose rock for collectors to quickly grab. It works more laterally than
//! deep but tries to stick to deposits of harder material exposed to the
//! surface. it reaches an upgradeable number of meters under the surface and
//! becomes the main scouring agent. I prefer it actually dig and toss material
//! around like a creature instead of a precision instrument.")
//!
//! States: 1 worrying a spot (its claws crunch the ground ahead of it to
//! rubble, every other clump thrown over its shoulder), 2 lurching along to
//! the hardest ground near it. Never a straight pass: it stops where the rock
//! is hard and goes on when the spot is spent or its patience is.
//!
//! Tiers: Elite (the seam-follower) takes hardness 7-8 and reaches 1.5x as
//! deep; Overclocked (RAMPAGE) crunches on the Accelerator's surges and
//! throws its spoil two to three times as far, into the cutters there.

use super::*;

/// Its body: claws this far ahead of its middle (m), a spot worried for
/// 3-8 s (seeded), a lurch 4-10 m.
const CLAW_AHEAD_M: f64 = 10.0;
const CLAW_HALF_W: i64 = 3;

impl Sim {
    /// Whether a tiller has work here now (units/hulls.rs builds one only then; a live flock is
    /// already asked for): unbroken ground it can take (hardness 1 to its hardest, not loosened,
    /// not the core) within its reach of the surface, at least `tiller_useful_cells` of it in the
    /// columns sampled every 10 m across 120 m of a working flock's ground. Rubble the cutters
    /// take at once, a sea, or rock too hard for its claws is no work.
    pub(crate) fn tiller_useful(&self) -> bool {
        let elite = self.eco.hulls.get("tiller").is_some_and(|h| h.elite);
        let hardest = self.tiller_hardest(elite);
        let reach = self.knob("tiller_reach_m", 4.0) * if elite { 1.5 } else { 1.0 };
        let want = self.world.tune.get("tiller_useful_cells", 30.0);
        for h in self.live_sites() {
            let p = self.site_pos(h);
            let a = p.1.atan2(p.0);
            let rr = len(p).max(1.0);
            let mut n = 0.0;
            for i in -6..=6 {
                let g = self.rig_ground(a + i as f64 * 10.0 / rr);
                let gr = len(g).max(1.0);
                for d in 0..reach.ceil() as i64 {
                    let k = (d as f64 + 0.5) / gr;
                    let c = cell_of((g.0 - g.0 * k, g.1 - g.1 * k));
                    if self.tiller_takes(c, hardest) {
                        n += 1.0;
                    }
                }
            }
            if n >= want {
                return true;
            }
        }
        false
    }

    /// The hardest rock its claws take: 6 (iron-nickel is 7, diamond 10), Elite 2 more; the run
    /// tree's TEETH raise it (`tiller_hardest`, a factor: 1.17 makes 7).
    fn tiller_hardest(&self, elite: bool) -> u8 {
        let h = self.knob("tiller_hardest", 6.0) + if elite { 2.0 } else { 0.0 };
        (h + 1e-6).floor().clamp(1.0, 10.0) as u8
    }

    /// Whether cell `c` is ground it would crunch: solid, unbroken, not past `hardest`, not the
    /// body's core (the prize is the cutters' to take, whole), and worth it: a cutter would spend
    /// at least `tiller_worth_s` cutting it (as the cutters are now: they pick up a loose cell in
    /// half a second, so soft rock they cut in two or three is no saving worth its energy).
    fn tiller_takes(&self, c: (i64, i64), hardest: u8) -> bool {
        if self.loose.contains(&c) || self.world.planet.core.as_ref().is_some_and(|k| k.holds(c.0, c.1)) {
            return false;
        }
        let h = self.rig_hardness(c);
        if h == 0 || h > hardest {
            return false;
        }
        let hv = &self.eco.harvester;
        let mat = self.world.planet.mats.get(self.world.material(c.0, c.1));
        hv.dig_s_for(h) / hv.cargo_kg.max(1.0) * mat.density >= self.knob("tiller_worth_s", 4.0)
    }
    pub(super) fn tiller_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        // Upgradeable (its run-tree branch, units/hulls.rs `knob`): reach under the surface,
        // cells crunched a second, the hardest rock it takes, what it pays to break a cell, the
        // share of clumps it throws, its lurch.
        let reach = self.knob("tiller_reach_m", 4.0) * if elite { 1.5 } else { 1.0 };
        let rate = self.knob("tiller_rate", 14.0) * pace;
        let hardest = self.tiller_hardest(elite);
        // (Its claws crush rock to rubble where a cutter cuts it out a load at a time: it pays
        // half what the cutters would for the same rock, `rig_break_cost`.)
        let thrift = self.knob("tiller_thrift", 0.5);
        let throw_share = self.knob("tiller_throw", 0.5).clamp(0.0, 1.0);
        let a = r.pos.1.atan2(r.pos.0);
        let rr = len(r.pos).max(1.0);
        let up = (r.pos.0 / rr, r.pos.1 / rr);
        let along = (-up.1 * r.dir, up.0 * r.dir);
        match r.state {
            1 => {
                // Sit on the ground it is digging.
                let g = self.rig_ground(a);
                r.pos = g;
                let ca = a + r.dir * CLAW_AHEAD_M / rr;
                let claw = self.rig_ground(ca);
                r.mark = claw;
                let cr = len(claw).max(1.0);
                let cu = (claw.0 / cr, claw.1 / cr);
                let ct = (-cu.1 * r.dir, cu.0 * r.dir);
                // The cells its claws reach: the ground under them, to `reach`
                // deep, hard enough to be worth it and not past its limit.
                let mut cells: Vec<(i64, i64)> = Vec::new();
                let mut seen = std::collections::HashSet::new();
                let mut why = [0u32; 3];
                for d in 0..reach.ceil() as i64 {
                    for s in -CLAW_HALF_W - 1..=CLAW_HALF_W + 3 {
                        let p = (claw.0 - cu.0 * (d as f64 + 0.5) + ct.0 * s as f64, claw.1 - cu.1 * (d as f64 + 0.5) + ct.1 * s as f64);
                        let c = cell_of(p);
                        if !seen.insert(c) {
                            continue;
                        }
                        if self.loose.contains(&c) {
                            why[0] += 1;
                            continue;
                        }
                        if !self.tiller_takes(c, hardest) {
                            // (Open, the core, too hard, or too soft to be worth it.)
                            why[if self.rig_hardness(c) > hardest { 2 } else { 1 }] += 1;
                            continue;
                        }
                        cells.push(c);
                    }
                }
                if std::env::var_os("DFT_RIGDBG").is_some() {
                    eprintln!("  tiller cells {} loose {} open or soft {} too hard {}", cells.len(), why[0], why[1], why[2]);
                }
                let mut n = (rate.floor() as usize).min(cells.len());
                // (It pays what a cutter would for the rock it breaks: rigs.rs `rig_break_cost`;
                // short of energy it waits, claws idle.)
                // (It keeps the reserve's floor, as the Maw does: a reserve drawn to nothing is a
                // brownout, which halts the cutters it works for.)
                let e = self.rig_break_cost(&cells[..n]) * thrift;
                if (e > 0.0 && self.energy - e < self.energy_floor()) || !self.rig_pay(e) {
                    n = 0;
                }
                let mut crunched = 0usize;
                let mut thrown = 0usize;
                let mut i = 0;
                while i < n {
                    let h = rig_hash(r.seed, self.tick as i64, i as i64);
                    // A clump in three goes over its shoulder; the rest is
                    // crunched to rubble where it lies.
                    // (Half by default, the hash's own bit as before; the run tree's SPILL
                    // moves the share.)
                    let throw = if throw_share >= 0.5 { h % 2 == 0 || crate::noise::unit(h ^ 0x7A) < (throw_share - 0.5) * 2.0 } else { h % 2 == 0 && crate::noise::unit(h ^ 0x7A) < throw_share * 2.0 };
                    if throw {
                        let k = (4 + (h >> 8) % 5) as usize;
                        let clump: Vec<(i64, i64)> = cells[i..(i + k).min(n)].to_vec();
                        i += clump.len();
                        // Over the shoulder: back and up, 15-25 m (RAMPAGE: 2-3x).
                        let range = (15.0 + 10.0 * crate::noise::unit(h ^ 0x77)) * if oc { 2.0 + crate::noise::unit(h ^ 0x78) } else { 1.0 } * crate::spectacle::factor(|k, d| self.world.tune.get(k, d), crate::spectacle::Part::TillerThrow);
                        let v = (range * 9.8).sqrt();
                        let side = 0.15 * (crate::noise::unit(h ^ 0x79) - 0.5);
                        let vel = ((-ct.0 + side * cu.0) * v * 0.7 + cu.0 * v * 0.72, (-ct.1 + side * cu.1) * v * 0.7 + cu.1 * v * 0.72);
                        let from = (claw.0 + cu.0 * 2.0, claw.1 + cu.1 * 2.0);
                        let kg = self.rig_throw(&clump, from, vel);
                        r.thrown_kg += kg;
                        r.worked_kg += kg;
                        thrown += clump.len();
                        if oc {
                            // Where RAMPAGE's boulders come down, cutters die.
                            let land = (from.0 - ct.0 * range, from.1 - ct.1 * range);
                            let hurt = self.rig_harm(land, 6.0, 4);
                            r.harmed += hurt;
                        }
                    } else {
                        let c = cells[i];
                        i += 1;
                        let m = self.world.material(c.0, c.1);
                        if self.rig_loosen(c) {
                            r.worked_kg += self.world.planet.mats.get(m).density;
                            crunched += 1;
                        }
                    }
                }
                r.b = crunched as f64;
                r.c = thrown as f64;
                r.a += pace;
                let patience = 3.0 + 5.0 * crate::noise::unit(r.seed ^ r.since);
                let spent = cells.is_empty();
                if (spent || self.rig_in(r) >= patience) && pace > 0.0 {
                    // Off along the hardest ground near it.
                    let goal = self.tiller_next(r, a, rr, hardest);
                    r.goal = goal;
                    self.rig_set(r, 2);
                }
            }
            2 => {
                let step = self.knob("tiller_step_m", 6.0) * pace.max(0.0);
                let ga = r.goal.1.atan2(r.goal.0);
                let d = ang_dist(a, ga) * rr;
                let na = if d <= step { ga } else { a + (ga - a).signum() * step / rr };
                // (The short way round.)
                let na = if (ga - a).abs() > std::f64::consts::PI { a - (ga - a).signum() * step.min(d) / rr } else { na };
                r.pos = self.rig_ground(na);
                r.b = 0.0;
                r.c = 0.0;
                let _ = along;
                if d <= step || self.rig_in(r) > 12.0 {
                    self.rig_set(r, 1);
                }
            }
            _ => self.rig_set(r, 1),
        }
    }

    /// Where it goes next: of the ground up to 60 m along either way, the spot
    /// whose claws would meet the most hard rock it can take near the surface
    /// (ground the cutters have loosened already is no work), nearer spots and
    /// its own way a little preferred; if none, on 12-20 m its own way. It stays
    /// within `tiller_roam_m` of a working flock (ground it breaks anywhere else
    /// waits there for cutters): past that it heads back toward the nearest.
    fn tiller_next(&mut self, r: &mut Rig, a: f64, rr: f64, hardest: u8) -> (f64, f64) {
        let roam = self.world.tune.get("tiller_roam_m", 140.0);
        // (The nearest working flock, along its own way (m; negative behind it).)
        let flock = self.live_sites().into_iter().map(|h| {
            let p = self.site_pos(h);
            let d = (p.1.atan2(p.0) - a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            d * rr * r.dir
        }).min_by(|x, y| x.abs().total_cmp(&y.abs()));
        let far = flock.filter(|f| f.abs() > roam);
        let mut best: Option<(f64, f64)> = None;
        let steps: Vec<f64> = if far.is_some() { Vec::new() } else { (1..=10).flat_map(|i| [i as f64 * 6.0, -(i as f64) * 6.0]).collect() };
        for (j, k) in steps.into_iter().enumerate() {
            if flock.is_some_and(|f| (f - k).abs() > roam) {
                continue;
            }
            let na = a + r.dir * k / rr;
            let ca = na + r.dir * k.signum() * CLAW_AHEAD_M / rr;
            let g = self.rig_ground(ca);
            let gr = len(g).max(1.0);
            let mut score = 0.0;
            for d in 0..3 {
                for s in [-2.0, 0.0, 2.0] {
                    let p = (g.0 - g.0 / gr * (d as f64 + 0.5) - g.1 / gr * s, g.1 - g.1 / gr * (d as f64 + 0.5) + g.0 / gr * s);
                    let c = cell_of(p);
                    if self.tiller_takes(c, hardest) {
                        score += self.rig_hardness(c) as f64;
                    }
                }
            }
            if score <= 0.0 {
                continue;
            }
            // (Nearer and its own way a little preferred, and a little seeded whim.)
            score *= 1.0 - k.abs() / 120.0;
            score += if k > 0.0 { 1.0 } else { 0.0 } + 0.5 * crate::noise::unit(rig_hash(r.seed, self.tick as i64, j as i64));
            if best.is_none_or(|b| score > b.0) {
                best = Some((score, k));
            }
        }
        let k = match (best, far, flock) {
            (_, Some(f), _) => f.signum() * (f.abs() - 0.5 * roam).min(60.0),
            (Some((_, k)), _, _) => k,
            (None, _, Some(f)) if f.abs() > 0.5 * roam => f.signum() * (12.0 + 8.0 * crate::noise::unit(r.seed ^ self.tick)),
            _ => 12.0 + 8.0 * crate::noise::unit(r.seed ^ self.tick),
        };
        if k < 0.0 {
            r.dir = -r.dir;
        }
        let na = a + (k.abs() * r.dir) / rr;
        (na.cos() * rr, na.sin() * rr)
    }
}
