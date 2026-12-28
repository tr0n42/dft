//! The necromancer (Benjamin, 23 Dec: "it's a super fast ship that just goes
//! around resurrecting rapidly as long as there's energy to do so"), a
//! lottery unit (docs/design/unit-roster.md; the art director's "burying
//! beetle", docs/art-direction/2026-12-28-unit-set/direction.md).
//!
//! What it raises: the swarm's wrecks. A cutter lost in the field falls as
//! one cell of drone scrap where it died (bodies.rs `wreck`, booked as
//! deposited: matter from the swarm). The necromancer finds the nearest
//! wreck on the ground, dives onto it, clamps on and welds for 1-2 s; the
//! scrap cell leaves the ground (booked back off the body: the swarm's own
//! matter, as it came) and the wreck flies again, stiffly, to the nearest
//! flock's cloud, where it joins as a cutter (a slot, `slot_join`). The
//! scrap's 100 kg is the cutter's 100 kg (a cell of scrap is one cutter's
//! worth, data/materials.toml). Each raise draws energy from the swarm's
//! reserve (booked as building cutters); it stops while the reserve is
//! below the floor kept back from purchases, and hovers until it fills.
//!
//! States: 1 looking (hovering, sweeping the ground either side), 2 diving
//! to a wreck, 3 clamped on and welding, 4 out of energy (hovering, spine
//! dark). `pts` holds the wrecks in flight, four points each: where it rose
//! from, the cloud it flies to, (set off, arrive) in game s, (flock, 0).
//! `a` energy spent (E), `b` raised, `c` the wreck it is on (1) or not,
//! `d` the reserve's fill (0-1), for its spine.

use super::*;

/// How fast it flies (m/s), how high it hovers while looking (m), how far
/// either way along the ground it looks for wrecks (m).
const FLY_M_S: f64 = 70.0;
const HOVER_M: f64 = 14.0;
/// A raised wreck's flight to its flock (m/s; at least `RAISE_MIN_S`).
const RAISE_M_S: f64 = 28.0;
const RAISE_MIN_S: f64 = 2.0;

impl Sim {
    pub(super) fn necromancer_step(&mut self, r: &mut Rig) {
        // Upgradeable: how far it looks, how long a weld takes, what a raise
        // costs against a new cutter's energy.
        let look_m = self.world.tune.get("necromancer_reach_m", 160.0);
        let weld_s = self.world.tune.get("necromancer_weld_s", 1.2);
        let share = self.world.tune.get("necromancer_energy_share", 0.6);
        let cost = self.eco.harvester.energy_cost * share;
        let now_s = self.tick as f64 * self.eco.tick_s;
        let a = r.pos.1.atan2(r.pos.0);
        r.d = if self.grid.cap > 0.0 { (self.energy / self.grid.cap).clamp(0.0, 1.0) } else { 0.0 };
        // Wrecks home: each joins its flock's cloud.
        let mut i = 0;
        while i + 3 < r.pts.len() {
            if r.pts[i + 2].1 <= now_s {
                let h = r.pts[i + 3].0 as usize;
                let h = if h < self.hubs.len() && !self.flock[h].dead { Some(h) } else { self.necro_flock(r.pts[i + 1]) };
                match h {
                    Some(h) => self.slot_join(h),
                    // (No flock left to join: it goes up into the mother
                    // swarm as a built cutter's worth of mass.)
                    None => self.mass += self.eco.harvester.mass_cost,
                }
                r.pts.drain(i..i + 4);
            } else {
                i += 4;
            }
        }
        let afford = self.energy - cost >= self.energy_floor();
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  necromancer: cutters {} lost {} wrecks fallen {} reserve {:.0} (floor {:.0}) raised {}", self.slot_count(), self.deaths, self.bodies.stats.wrecks, self.energy, self.energy_floor(), r.b);
        }
        match r.state {
            1 | 4 => {
                r.c = 0.0;
                if !afford {
                    // Out of energy: it hovers where it is till the reserve fills.
                    if r.state != 4 {
                        self.rig_set(r, 4);
                    }
                    let g = self.rig_ground(a);
                    let gr = len(g).max(1.0);
                    approach(&mut r.pos, (g.0 + g.0 / gr * HOVER_M, g.1 + g.1 / gr * HOVER_M), FLY_M_S * 0.3);
                    return;
                }
                if r.state == 4 {
                    self.rig_set(r, 1);
                }
                if let Some(c) = self.necro_find(a, look_m) {
                    r.goal = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
                    self.necro_claim(c, true);
                    self.rig_set(r, 2);
                    // (On its way at once: it is fast.)
                    self.necro_dive(r);
                } else {
                    // Nothing near: it sweeps on along the ground its way,
                    // turning back now and then (seeded).
                    if crate::noise::unit(rig_hash(r.seed, self.tick as i64, 3)) < 0.08 {
                        r.dir = -r.dir;
                    }
                    let rr = len(r.pos).max(1.0);
                    let na = a + r.dir * FLY_M_S * 0.6 / rr;
                    let g = self.rig_ground(na);
                    let gr = len(g).max(1.0);
                    approach(&mut r.pos, (g.0 + g.0 / gr * HOVER_M, g.1 + g.1 / gr * HOVER_M), FLY_M_S);
                }
            }
            2 => self.necro_dive(r),
            3 => {
                let scrap = self.world.planet.mats.id("drone-scrap").ok();
                // (Scrap is loose: it may have slid or settled a cell or two.)
                let c0 = cell_of(r.goal);
                let here = scrap.and_then(|sm| {
                    (0..25).map(|k| (c0.0 + k % 5 - 2, c0.1 + k / 5 - 2)).filter(|q| self.world.material(q.0, q.1) == sm).min_by_key(|q| (q.0 - c0.0).abs() + (q.1 - c0.1).abs())
                });
                self.necro_claim(c0, false);
                let Some(c) = here else {
                    // (Gone under it: taken by a cutter, buried, blown away.)
                    if std::env::var_os("DFT_RIGDBG").is_some() {
                        eprintln!("  necromancer: the wreck at {c0:?} is gone ({} there)", self.world.planet.mats.get(self.world.material(c0.0, c0.1)).name);
                    }
                    self.rig_set(r, 1);
                    return;
                };
                r.goal = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
                self.necro_claim(c, true);
                r.c = 1.0;
                let gr = len(r.goal).max(1.0);
                r.pos = (r.goal.0 + r.goal.0 / gr * 1.5, r.goal.1 + r.goal.1 / gr * 1.5);
                let weld = weld_s * (0.7 + 0.6 * crate::noise::unit(r.seed ^ r.since));
                // (The second it arrived in counts: it clamps on as it lands.)
                if self.rig_in(r) + 1.0 + 1e-9 < weld {
                    return;
                }
                if !afford {
                    self.necro_claim(c, false);
                    self.rig_set(r, 4);
                    return;
                }
                // Raised: the scrap cell off the ground, back off the body's
                // books (it came from the swarm), the energy spent.
                let m = scrap.unwrap_or(VACUUM);
                if self.world.lift_cell(c.0, c.1).is_some() {
                    self.cell_lifted(c);
                    let d = self.world.planet.mats.get(m).density;
                    self.world.ledger.aloft[m as usize] -= d;
                    self.world.ledger.deposited[m as usize] -= d;
                    self.spend_energy(Use::Cutters, cost);
                    r.a += cost;
                    r.b += 1.0;
                    r.worked_kg += d;
                    let h = self.necro_flock(r.goal);
                    let to = match h {
                        Some(h) => self.dock_pos(h, self.pick_dock(h, self.site_pos(h))),
                        None => self.mother_over(a),
                    };
                    let fly = (dist2(r.goal, to).sqrt() / RAISE_M_S).max(RAISE_MIN_S);
                    r.pts.push(r.goal);
                    r.pts.push(to);
                    r.pts.push((now_s, now_s + fly));
                    r.pts.push((h.map_or(f64::MAX, |h| h as f64), 0.0));
                    if std::env::var_os("DFT_RIGDBG").is_some() {
                        eprintln!("  necromancer raised a wreck at {},{} -> flock {:?} in {:.1} s ({:.0} E, reserve {:.0})", c.0, c.1, h, fly, cost, self.energy);
                    }
                }
                r.c = 0.0;
                self.rig_set(r, 1);
                // (Straight on to the next.)
                if let Some(c) = self.necro_find(r.goal.1.atan2(r.goal.0), look_m) {
                    r.goal = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
                    self.necro_claim(c, true);
                    self.rig_set(r, 2);
                }
            }
            _ => self.rig_set(r, 1),
        }
    }

    /// A second's flight toward the wreck at `r.goal`; on it, clamped.
    fn necro_dive(&mut self, r: &mut Rig) {
        let gr = len(r.goal).max(1.0);
        let on = (r.goal.0 + r.goal.0 / gr * 1.5, r.goal.1 + r.goal.1 / gr * 1.5);
        if approach(&mut r.pos, on, FLY_M_S) {
            self.rig_set(r, 3);
        }
    }

    /// The nearest wreck (a cell of drone scrap lying on the ground) within
    /// `reach` m along the ground of direction `a`: the ground's top few
    /// cells looked at every metre, nearest first.
    fn necro_find(&self, a: f64, reach: f64) -> Option<(i64, i64)> {
        let scrap = self.world.planet.mats.id("drone-scrap").ok()?;
        let g0 = self.ground_at(a, false);
        let rr = g0.max(1.0);
        let steps = reach.ceil() as i64;
        let mut near = [g0, g0];
        for k in 0..=steps {
            for (s, side) in [(1.0, 0usize), (-1.0, 1)] {
                if k == 0 && side == 1 {
                    continue;
                }
                let na = a + s * k as f64 / rr;
                let g = self.ground_from(na, false, near[side]);
                near[side] = g;
                let (ux, uy) = (na.cos(), na.sin());
                for d in 0..8 {
                    let q = g - 0.5 - d as f64;
                    let c = ((ux * q).floor() as i64, (uy * q).floor() as i64);
                    if self.world.material(c.0, c.1) == scrap {
                        return Some(c);
                    }
                }
            }
        }
        None
    }

    /// A wreck claimed (or let go): marked as taken for the cutters'
    /// choosing, so none sets out to pick it up while it dives on it.
    fn necro_claim(&mut self, c: (i64, i64), on: bool) {
        const CLAIM: u8 = 100;
        let n = self.reserved.get(&c).copied().unwrap_or(0);
        let n = if on { n.max(CLAIM) } else if n >= CLAIM { n - CLAIM } else { n };
        if n == 0 {
            self.reserved.remove(&c);
        } else {
            self.reserved.insert(c, n);
        }
    }

    /// The live flock nearest `p`.
    fn necro_flock(&self, p: (f64, f64)) -> Option<usize> {
        self.live_sites().into_iter().filter(|&h| self.hubs[h].kind == HubKind::Seed).min_by(|&x, &y| dist2(self.site_pos(x), p).total_cmp(&dist2(self.site_pos(y), p)))
    }
}
