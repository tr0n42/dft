//! The phage (Benjamin, 28 Dec: "a localized flock that is driven by a large
//! machine that generates specialized cutters that are far more effective
//! than existing cutters, digging out a radius of material, recalling said
//! drones, then moving on to another spot."), a lottery unit
//! (docs/design/unit-roster.md; the art director's "brood-back",
//! docs/art-direction/2026-12-28-unit-set/direction.md).
//!
//! A hive that squats over a spot on its legs, its brood of cutters (made of
//! its own mass, carried in it) pouring out of the pores on its back to dig
//! a round pit under it, then pouring back in with their loads; it sends
//! the load up to the mother swarm as a stream of its brood, and walks on.
//!
//! In the sim the brood is a dig rate over a radius (no cutter is tracked):
//! each second it takes the nearest cells to the pit's middle, up to its
//! rate, cut whole and booked as the swarm's cutters book a cut (the
//! world's ledger, what is on its way, the flocks' mix), held in the hive
//! until it sends them up; then credited to the swarm as a hauler's load
//! delivered is.
//!
//! Its brood pays for what it cuts as the swarm's cutters do
//! (`rig_break_cost`; the accuracy critic, 28 Dec: 80 t/s cut free); short of
//! energy it cuts what the store affords. Its pit is never a formula's bowl:
//! its reach swells and shrinks round the pit in seeded lobes (the cinematic
//! critic), and when the brood is recalled the soft ground at the rim (powder,
//! rubble, rock soft as clay) slumps back to 35 degrees into the pit (the
//! accuracy critic: loose layers don't stand vertical).
//!
//! States: 1 settling (pores opening), 2 digging, 3 recalling its brood,
//! 4 walking on (sending the load up as it goes). `mark` the pit's middle
//! (on the ground as it was), `a` the dig front's reach (m), `b` cells cut
//! this second, `c` and `d` the hold (kg, credit), `goal` where it walks.

use super::*;

/// The pit's reach (m) and how far beyond it the hive's feet stand; the
/// brood's dig rate (cells a second); the hardest rock it takes.
const FEET_PAST_M: f64 = 4.0;
const HARDEST: u8 = 8;

impl Sim {
    pub(super) fn phage_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        // Upgradeable: the pit's reach, the brood's dig rate, how far it walks.
        let reach = self.world.tune.get("phage_radius_m", 16.0);
        let rate = self.world.tune.get("phage_rate", 30.0) * pace;
        let gap = self.world.tune.get("phage_walk_m", 14.0);
        let a = r.pos.1.atan2(r.pos.0);
        match r.state {
            1 => {
                // Settling: squats on the ground, the pit's middle under it.
                let g = self.rig_ground(a);
                r.pos = g;
                r.mark = g;
                r.a = 0.0;
                if self.rig_in(r) >= 1.0 {
                    self.rig_set(r, 2);
                }
            }
            2 => {
                let c0 = r.mark;
                let cells = self.phage_cells(c0, reach, r.seed);
                let mut n = (rate.floor() as usize).min(cells.len());
                // What the store affords of it, paid.
                let mut e = 0.0;
                for (i, &(c, _)) in cells.iter().take(n).enumerate() {
                    let ec = self.rig_break_cost(&[c]);
                    if e + ec > self.energy {
                        n = i;
                        break;
                    }
                    e += ec;
                }
                self.rig_pay(e);
                let mut cut = 0usize;
                for &(c, d) in cells.iter().take(n) {
                    let (kg, cr) = self.phage_cut(c);
                    if kg > 0.0 {
                        r.c += kg;
                        r.d += cr;
                        r.worked_kg += kg;
                        r.a = r.a.max(d);
                        cut += 1;
                    }
                }
                r.b = cut as f64;
                if std::env::var_os("DFT_RIGDBG").is_some() {
                    eprintln!("  phage cut {cut} of {} left in reach, front {:.1} m, hold {:.0} kg", cells.len(), r.a, r.c);
                }
                // Done: nothing left in reach (or past its patience). Its soft rim slumps in.
                if (cells.len() <= n || self.rig_in(r) > 60.0) && pace > 0.0 {
                    r.a = reach;
                    self.phage_slump(r, reach);
                    self.rig_set(r, 3);
                }
            }
            3 => {
                r.b = 0.0;
                // (Four seconds: the brood pours back in and it rises off its pit, so the pit is
                // seen before it walks on; the cinematic critic.)
                if self.rig_in(r) >= 4.0 {
                    // The load up to the mother swarm (its brood carries it up
                    // as it walks), credited as a hauler's delivery is.
                    self.phage_deliver(r.c, r.d);
                    r.c = 0.0;
                    r.d = 0.0;
                    let rr = len(r.mark).max(1.0);
                    let na = a + r.dir * (2.0 * (reach + FEET_PAST_M) + gap) / rr;
                    r.goal = self.rig_ground(na);
                    self.rig_set(r, 4);
                }
            }
            4 => {
                // A slow walk, never across its own pit's floor: over the pit
                // it keeps the rim's height.
                let step = 5.0 * pace.max(0.0);
                let rr = len(r.pos).max(1.0);
                let ga = r.goal.1.atan2(r.goal.0);
                let d = ang_dist(a, ga) * rr;
                let way = if ang_dist(a + 1e-6, ga) < ang_dist(a, ga) { 1.0 } else { -1.0 };
                let na = if d <= step { ga } else { a + way * step / rr };
                let g = self.rig_ground(na);
                let pa = r.mark.1.atan2(r.mark.0);
                let rim = len(r.mark);
                let over_pit = ang_dist(na, pa) * rim < reach + FEET_PAST_M;
                r.pos = if over_pit && len(g) < rim { (na.cos() * rim, na.sin() * rim) } else { g };
                if d <= step || self.rig_in(r) > 30.0 {
                    self.rig_set(r, 1);
                }
            }
            _ => self.rig_set(r, 1),
        }
    }

    /// The pit's reach toward angle `th` round its middle (radians, the world's): `reach`
    /// swollen and shrunk in seeded lobes (0.8-1.2 of it), never a formula's bowl.
    fn phage_reach(reach: f64, seed: u64, th: f64) -> f64 {
        let x = th.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * 7.0;
        let (i, f) = (x.floor() as i64, x.fract());
        let n = |j: i64| crate::noise::unit(rig_hash(seed ^ 0x9A6E, j.rem_euclid(7), 0));
        let k = f * f * (3.0 - 2.0 * f);
        reach * (0.8 + 0.4 * (n(i) + (n(i + 1) - n(i)) * k))
    }

    /// The cells the brood can take within its reach of `c0` (lobed, `phage_reach`), nearest
    /// first against that reach (with the distance of each).
    fn phage_cells(&self, c0: (f64, f64), reach: f64, seed: u64) -> Vec<((i64, i64), f64)> {
        let mut out = Vec::new();
        let k = (reach * 1.2).ceil() as i64 + 1;
        let (cx, cy) = (c0.0.floor() as i64, c0.1.floor() as i64);
        let pit = seed ^ (cx as u64).wrapping_mul(0x9E37) ^ cy as u64;
        for dy in -k..=k {
            for dx in -k..=k {
                let c = (cx + dx, cy + dy);
                let (px, py) = (c.0 as f64 + 0.5 - c0.0, c.1 as f64 + 0.5 - c0.1);
                let lobe = Self::phage_reach(reach, pit, py.atan2(px));
                let d = (px * px + py * py).sqrt() * reach / lobe;
                if d > reach {
                    continue;
                }
                let h = self.rig_hardness(c);
                if h == 0 || h > HARDEST {
                    continue;
                }
                let m = self.world.material(c.0, c.1);
                if self.world.planet.mats.get(m).name == "heart" {
                    continue;
                }
                out.push((c, d));
            }
        }
        out.sort_by(|x, y| x.1.total_cmp(&y.1).then(x.0.cmp(&y.0)));
        out
    }

    /// The pit done: soft ground at its rim standing steeper than 35 degrees slumps into it.
    /// For each column round the rim, the soft cells over the line rising at 35 degrees from
    /// where the soft ground meets the pit's wall (or its floor).
    fn phage_slump(&mut self, r: &mut Rig, reach: f64) {
        let c0 = r.mark;
        let rr = len(c0).max(1.0);
        let (ux, uy) = (c0.0 / rr, c0.1 / rr);
        let (sx, sy) = (-uy, ux);
        let tan = 35f64.to_radians().tan();
        let a0 = c0.1.atan2(c0.0);
        let mut cells = Vec::new();
        let mut pushes = Vec::new();
        for side in [-1.0f64, 1.0] {
            // From the rim outward: the open pit's edge at the surface, then 12 m beyond.
            let mut edge = None;
            for k in 0..((reach * 1.3) as i64 + 14) {
                let x = side * k as f64;
                let a = a0 + x / rr;
                let g = self.ground_at(a, true);
                let top = cell_of((a.cos() * (g - 0.5), a.sin() * (g - 0.5)));
                // (The pit's open edge: where the ground stands again near the old surface.)
                if edge.is_none() {
                    if g > rr - 1.5 && k as f64 > reach * 0.5 {
                        edge = Some(k as f64);
                    } else {
                        continue;
                    }
                }
                let e = edge.unwrap_or(0.0);
                let out = k as f64 - e;
                // The soft layer's depth here (to the first hard cell, at most 12 m).
                let mut soft = 0.0;
                while soft < 12.0 {
                    let q = (a.cos() * (g - 0.5 - soft), a.sin() * (g - 0.5 - soft));
                    if !self.rig_soft(cell_of(q)) {
                        break;
                    }
                    soft += 1.0;
                }
                let keep = out * tan;
                if soft <= keep + 0.5 {
                    if out > soft / tan + 1.0 {
                        break;
                    }
                    continue;
                }
                // Over the 35-degree line from the soft layer's foot at the edge: slumps.
                let mut d = 0.0;
                while d < soft - keep {
                    let q = (a.cos() * (g - 0.5 - d), a.sin() * (g - 0.5 - d));
                    cells.push(cell_of(q));
                    pushes.push(side);
                    d += 1.0;
                }
                let _ = top;
            }
        }
        let (mut l, mut rgt) = (Vec::new(), Vec::new());
        for (c, s) in cells.into_iter().zip(pushes) {
            if s < 0.0 { l.push(c) } else { rgt.push(c) }
        }
        // (Toward the pit: from the left rim rightward and from the right rim leftward.)
        let kg = self.rig_slump(&l, (sx * 0.7, sy * 0.7)) + self.rig_slump(&rgt, (-sx * 0.7, -sy * 0.7));
        r.worked_kg += kg;
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  phage: the rim slumps, {} + {} cells, {kg:.0} kg", l.len(), rgt.len());
        }
    }

    /// The brood cuts cell `c` whole: booked as a cutter's cut is. The kg
    /// taken and what they are worth.
    fn phage_cut(&mut self, c: (i64, i64)) -> (f64, f64) {
        let m = self.world.material(c.0, c.1);
        if m == VACUUM {
            return (0.0, 0.0);
        }
        let mat = self.world.planet.mats.get(m);
        let (density, mult) = (mat.density, mat.multiplier);
        // (Part cut by a cutter already: that part is on its way with it.)
        let kg = (density - self.progress.get(&c).copied().unwrap_or(0.0)).max(0.0);
        self.progress.remove(&c);
        self.reserved.remove(&c);
        self.world.mine_cell(c.0, c.1);
        self.undope(c, true);
        self.open_cell(c);
        self.cell_mined(c);
        if kg <= 0.0 {
            return (0.0, 0.0);
        }
        let comp = self.world.planet.mats.get(m).composition.clone();
        self.transit.add_composition(&self.world.planet.mats.elements, &comp, kg);
        self.mats_add(m, kg);
        self.window_mined += kg;
        (kg, kg * mult)
    }

    /// The hive's load delivered to the mother swarm (as a hauler's is).
    fn phage_deliver(&mut self, kg: f64, cr: f64) {
        if kg <= 0.0 {
            return;
        }
        let before = self.stock.kg.clone();
        self.transit.take(kg, Some(&mut self.stock));
        self.mats_take(kg, true);
        self.mass += cr;
        self.delivered_credited += cr;
        if self.mother.half < std::f64::consts::PI {
            let g = cr * self.eco.seed_swarm.mother_growth_share;
            self.mass -= g;
            self.spent_mass += g;
            self.mother.grown_kg += g;
            self.mother.lost_kg -= g.min(self.mother.lost_kg);
        }
        self.tithe_fuel(&before);
    }
}
