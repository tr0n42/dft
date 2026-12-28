//! The maw (Benjamin, 28 Dec: "WOrks like a tiller but much larger. It's
//! closer to a bulldozer that uses it's incredible power to scrape up layers
//! of material in a single direction and is irrespective of any specific
//! material."), "the Terrace-eater" (docs/art-direction/2026-12-28-unit-set/
//! direction.md): a 200 m bulldozer-millipede that scrapes the ground off a
//! layer at a time, whatever the rock.
//!
//! It works a strip: pass after pass, always the same way. Each pass its
//! jaw-blade takes everything between the ground and a flat floor one layer
//! under the last pass's, from the pass's start to the strip's end. Each pass
//! starts a bench further along than the one before, so the strip's start is
//! left as a flight of steps (the bench scar) and its floor flat. The cells
//! go up the conveyor on its spine and out of the spreader boom at its back,
//! falling as spoil heaps behind the strip for the cutters (all booked: they
//! are lifted and thrown, `rig_throw`). After the last pass it walks on to
//! the next strip.
//!
//! Breaking rock costs energy whoever does it: every cell it breaks draws
//! from the swarm's store what a cutter would spend cutting it (its upkeep
//! over the cutting time, `harvester.upkeep * dig_s_for(h) / cargo_kg` per
//! kg), times `maw_thrift`. Loose ground (rubble) is only lifted, free.
//! Short of energy it waits (state 3).
//!
//! States: 1 pushing (blade down), 2 reversing to the next pass's start
//! (blade up), 3 starved, waiting for energy.
//!
//! Tiers: Elite takes a deeper layer in one pass (`maw_elite_layer`, 1.7x)
//! and breaks rock for less (0.8x). Overclocked (GORGE): a second blade under
//! the first reaches ahead of it and scrapes the layer below, so each pass
//! takes two layers; the ground left over the lower blade's slot is an
//! overhang, which breaks off and falls into the slot (its cells loosened to
//! fall as the sim's settling drops them), killing the cutters under it. On
//! a surge the lower blade lunges further ahead, and the overhang is longer.
//!
//! What the screen gets (RigView): `a` the floor's depth under its middle
//! (m), `b` cells lifted this second, `c` the lower blade's lead (GORGE, m),
//! `d` the layer (m), `pts` the ground under it every 10 m from its back to
//! its front (21 points), `mark` the blade's foot.

use super::*;

/// Its length (m): the blade is this far ahead of its middle, the boom's tip
/// as far behind.
const HALF_LEN: f64 = 100.0;
/// The spreader boom's tip over its middle's ground (m).
const BOOM_UP: f64 = 56.0;

impl Sim {
    pub(super) fn maw_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        // Upgradeable (the run tree's GULLET): layer depth, push speed, strip
        // length, passes a strip, cells it can break a second (its power).
        let layer = self.world.tune.get("maw_layer_m", 3.0) * if elite { self.world.tune.get("maw_elite_layer", 1.7) } else { 1.0 };
        let push = self.world.tune.get("maw_push_m_s", 6.0);
        let strip = self.world.tune.get("maw_strip_m", 300.0);
        let bench = self.world.tune.get("maw_bench_m", 10.0);
        let passes = self.world.tune.get("maw_passes", 6.0).max(1.0) as u32;
        let power = self.world.tune.get("maw_power_cells", 60.0) * pace;
        let thrift = self.world.tune.get("maw_thrift", 1.0) * if elite { 0.8 } else { 1.0 };
        // Each pass takes this much (GORGE: its two blades, two layers).
        let take = if oc { 2.0 * layer } else { layer };
        if r.d == 0.0 {
            // Landed: its strip starts where its blade is now, the floor one
            // layer under the ground there.
            let a = r.pos.1.atan2(r.pos.0);
            let rr = len(r.pos).max(1.0);
            // It faces the way with the longer dry strip (never out over a sea
            // or a magma pool: its strip ends at the shore), the higher ground
            // breaking a near tie.
            let ahead = |sim: &Sim, d: f64| sim.maw_strip_from(a + d * HALF_LEN / rr, d, rr, strip);
            let (fwd, back) = (ahead(self, r.dir), ahead(self, -r.dir));
            if back.0 + 2.0 * back.1 > fwd.0 + 2.0 * fwd.1 + 1.0 {
                r.dir = -r.dir;
            }
            if std::env::var_os("DFT_RIGDBG").is_some() {
                eprintln!("  maw strips: its way {:.0} m dry (ground {:.1}), the other {:.0} m (ground {:.1})", fwd.0, fwd.1, back.0, back.1);
            }
            let a0 = a + r.dir * HALF_LEN / rr;
            // (Its floor's reference: the strip's median ground, so its
            // first pass bites along most of it however the ground slopes.)
            let (dry, g0) = self.maw_strip_from(a0, r.dir, rr, strip);
            r.goal = (a0.cos() * g0, a0.sin() * g0);
            r.pts = vec![(0.0, 0.0); 23];
            r.pts[22] = (dry.max(40.0), 0.0);
            r.c = 0.0;
            r.b = 0.0;
            r.a = 0.0;
            r.d = layer;
            r.mark = r.goal;
            self.maw_pass_set(r, 0, 0.0);
        }
        let a0 = r.goal.1.atan2(r.goal.0);
        let g0 = len(r.goal).max(1.0);
        let (pass, mut s) = self.maw_pass(r);
        // (Its strip's length: to the shore if there is one.)
        let strip = r.pts.get(22).map_or(strip, |p| p.0);
        // (The goal's radius is the ground its pass scrapes from: its floor
        // one take under it.)
        let floor = g0 - take;
        let dir = r.dir;
        let at_s = |s: f64| a0 + dir * s / g0;
        let mut lifted = 0usize;
        let mut lead = 0.0;
        match r.state {
            1 | 3 => {
                let start = pass as f64 * bench;
                // The swath its blade sweeps this second (it walks without
                // cutting until it reaches the pass's start).
                let want = push * pace;
                let mut cells: Vec<(i64, i64)> = Vec::new();
                let mut seen = std::collections::HashSet::new();
                let mut reached = s;
                let mut e_need = 0.0;
                let mut starved = false;
                let low_floor = floor;
                let up_floor = if oc { floor + layer } else { floor };
                // GORGE: the lower blade's lead over the upper (m): 4-10,
                // 16-30 on a surge (seeded).
                if oc {
                    let h = rig_hash(r.seed, self.tick as i64, 0x60);
                    lead = if pace > 1.5 { 16.0 + 14.0 * crate::noise::unit(h) } else { 4.0 + 6.0 * crate::noise::unit(h) };
                }
                let mut k = 0.0;
                while k < want && s + k < strip {
                    let sk = s + k + 0.5;
                    let mut col: Vec<(i64, i64)> = Vec::new();
                    if sk >= start {
                        self.maw_column(at_s(sk), up_floor, &mut col, &mut seen);
                        if oc {
                            // The lower blade, `lead` ahead, under the upper's floor.
                            let sl = (sk + lead).min(strip);
                            self.maw_band(at_s(sl), low_floor, up_floor, &mut col, &mut seen);
                        }
                    }
                    if cells.len() + col.len() > power.max(0.0) as usize && !cells.is_empty() {
                        break;
                    }
                    let e = self.maw_energy(&col) * thrift;
                    if self.energy - (e_need + e) < self.energy_floor() && e > 0.0 {
                        starved = true;
                        break;
                    }
                    e_need += e;
                    cells.extend(col);
                    k += 1.0;
                    reached = s + k;
                }
                if e_need > 0.0 {
                    self.spend_energy(crate::energy::Use::Units, e_need);
                }
                s = reached;
                // Up the conveyor and out of the boom: spoil thrown back off its tip.
                let mid_a = at_s(s - HALF_LEN);
                let mg = self.maw_ride(r, mid_a, g0);
                let up = (mid_a.cos(), mid_a.sin());
                let along = (-up.1 * r.dir, up.0 * r.dir);
                let tip = (up.0 * (mg + BOOM_UP) - along.0 * HALF_LEN, up.1 * (mg + BOOM_UP) - along.1 * HALF_LEN);
                for (j, clump) in cells.chunks(8).enumerate() {
                    let h = rig_hash(r.seed, self.tick as i64, 0x70 + j as i64);
                    // (Out of the hopper and down: a pour, heaping under the tip.)
                    let back = (0.5 + 2.5 * crate::noise::unit(h)) * crate::spectacle::factor(|k, d| self.world.tune.get(k, d), crate::spectacle::Part::MawSpew);
                    let lift = -1.0 - crate::noise::unit(h ^ 0x3);
                    let vel = (-along.0 * back + up.0 * lift, -along.1 * back + up.1 * lift);
                    let kg = self.rig_throw(clump, tip, vel);
                    r.thrown_kg += kg;
                    r.worked_kg += kg;
                }
                lifted = cells.len();
                if oc && lead > 0.0 && s > start {
                    // GORGE's overhang: the ground over the lower blade's slot,
                    // between the two blades, has nothing under it. It breaks
                    // off and falls.
                    let mut fell = 0;
                    let mut j = 0.0;
                    while j < lead {
                        let sj = s + j + 0.5;
                        if sj >= strip {
                            break;
                        }
                        let aa = at_s(sj);
                        let g = self.ground_at(aa, true);
                        let mut rad = up_floor + 0.5;
                        while rad < g {
                            let c = cell_of((aa.cos() * rad, aa.sin() * rad));
                            if self.rig_hardness(c) > 0 && self.rig_loosen(c) {
                                fell += 1;
                            }
                            rad += 1.0;
                        }
                        j += 1.0;
                    }
                    if fell > 0 {
                        let ma = at_s(s + lead * 0.5);
                        let foot = (ma.cos() * low_floor, ma.sin() * low_floor);
                        let hurt = self.rig_harm(foot, lead * 0.5 + 4.0, 8);
                        r.harmed += hurt;
                        if std::env::var_os("DFT_RIGDBG").is_some() {
                            eprintln!("  maw overhang {fell} cells over {lead:.0} m fall, {hurt} cutters under it");
                        }
                    }
                }
                if std::env::var_os("DFT_RIGDBG").is_some() {
                    eprintln!("  maw pass {pass} s {s:.1} floor at {floor:.1} lifted {lifted} e {e_need:.1} starved {starved}");
                }
                if starved && lifted == 0 {
                    if r.state != 3 {
                        self.rig_set(r, 3);
                    }
                } else if r.state == 3 {
                    self.rig_set(r, 1);
                }
                if s >= strip {
                    if pass + 1 >= passes {
                        // The strip is done: on to the next, beyond its end.
                        let na = at_s(strip + 30.0 + HALF_LEN);
                        let full = self.world.tune.get("maw_strip_m", 300.0);
                        let (dry, ng) = self.maw_strip_from(na, dir, g0, full);
                        r.pts[22] = (dry.max(40.0), 0.0);
                        r.goal = (na.cos() * ng, na.sin() * ng);
                        // (Its blade is now this far behind the new start.)
                        self.maw_pass_set(r, 0, -(30.0 + HALF_LEN));
                        self.rig_set(r, 1);
                    } else {
                        self.maw_pass_set(r, pass, s);
                        self.rig_set(r, 2);
                    }
                } else {
                    self.maw_pass_set(r, pass, s);
                }
            }
            2 => {
                // Back along the bench, blade up, to the next pass's start.
                let to = (pass as f64 + 1.0) * bench;
                s -= 2.0 * push * pace;
                if s <= to {
                    s = to;
                    // The next floor a take under this one, or under the
                    // strip's ground now if the cutters have taken it lower.
                    let (_, med) = self.maw_strip_from(a0, dir, g0, strip);
                    let next = (g0 - take).min(med);
                    r.goal = (a0.cos() * next, a0.sin() * next);
                    self.maw_pass_set(r, pass + 1, s);
                    self.rig_set(r, 1);
                } else {
                    self.maw_pass_set(r, pass, s);
                }
            }
            _ => self.rig_set(r, 1),
        }
        // Its body on the ground: its middle HALF_LEN behind the blade.
        let (_, s) = self.maw_pass(r);
        let a0 = r.goal.1.atan2(r.goal.0);
        let g0 = len(r.goal).max(1.0);
        let mid_a = a0 + r.dir * (s - HALF_LEN) / g0;
        let ride = self.maw_ride(r, mid_a, g0);
        r.pos = (mid_a.cos() * ride, mid_a.sin() * ride);
        let floor = g0 - take;
        r.a = (ride - floor).max(0.0);
        r.b = lifted as f64;
        r.c = lead;
        r.d = layer;
        let ba = a0 + r.dir * s / g0;
        r.mark = (ba.cos() * floor, ba.sin() * floor);
    }

    /// Its pass and its blade's place along the strip (m from its start),
    /// kept as `pts`' last point (pass, s), so the screen has them too.
    fn maw_pass(&self, r: &Rig) -> (u32, f64) {
        match r.pts.last() {
            Some(_) if r.pts.len() == 23 => (r.pts[21].0.max(0.0) as u32, r.pts[21].1),
            _ => (0, 0.0),
        }
    }

    fn maw_pass_set(&self, r: &mut Rig, pass: u32, s: f64) {
        // The ground under it, every 10 m from its back to its front, then
        // (pass, s).
        let a0 = r.goal.1.atan2(r.goal.0);
        let g0 = len(r.goal).max(1.0);
        let keep = r.pts.get(22).copied().unwrap_or((300.0, 0.0));
        let mut pts = Vec::with_capacity(23);
        for i in 0..21 {
            let u = -HALF_LEN + i as f64 * 10.0;
            let a = a0 + r.dir * (s - HALF_LEN + u) / g0;
            let g = self.ground_at(a, true);
            pts.push((a.cos() * g, a.sin() * g));
        }
        pts.push((pass as f64, s));
        pts.push(keep);
        r.pts = pts;
    }

    /// Its strip from direction `a0` its way `dir`: how far it runs dry (m,
    /// up to `most`; it ends at the first sea or pool, open or under 24 m of
    /// ground), and the median ground
    /// along it.
    fn maw_strip_from(&self, a0: f64, dir: f64, rr: f64, most: f64) -> (f64, f64) {
        let mut gs = Vec::new();
        let mut dry = 0.0;
        let mut k = 0.0;
        while k <= most {
            let aa = a0 + dir * k / rr;
            let g = self.ground_at(aa, true);
            // (Dry down to the deepest floor it will scrape: a pool under a
            // skin of dust counts.)
            let wet = (0..24).any(|d| {
                let c = cell_of((aa.cos() * (g - 0.5 - d as f64), aa.sin() * (g - 0.5 - d as f64)));
                let m = self.world.material(c.0, c.1);
                m != VACUUM && self.world.planet.mats.get(m).state == State::Liquid
            });
            if wet {
                break;
            }
            gs.push(g);
            dry = k;
            k += 5.0;
        }
        if gs.is_empty() {
            return (0.0, self.ground_at(a0, true));
        }
        gs.sort_by(|x, y| x.total_cmp(y));
        (dry, gs[gs.len() / 2])
    }

    /// The height its body rides at over direction `mid_a`: on the highest
    /// ground under its legs (its middle 150 m), as `pts` has it.
    fn maw_ride(&self, r: &Rig, mid_a: f64, g0: f64) -> f64 {
        let mut best: f64 = 0.0;
        for i in 2..18 {
            let u = -HALF_LEN + i as f64 * 10.0;
            let a = mid_a + r.dir * u / g0;
            best = best.max(self.ground_at(a, true));
        }
        best
    }

    /// The cells of one column at direction `a`, from the ground down to
    /// radius `floor` (solid or loose, never liquid nor the core).
    fn maw_column(&self, a: f64, floor: f64, out: &mut Vec<(i64, i64)>, seen: &mut std::collections::HashSet<(i64, i64)>) {
        let g = self.ground_at(a, true);
        self.maw_band(a, floor, g, out, seen);
    }

    /// The cells at direction `a` between radii `lo` and `hi`.
    fn maw_band(&self, a: f64, lo: f64, hi: f64, out: &mut Vec<(i64, i64)>, seen: &mut std::collections::HashSet<(i64, i64)>) {
        let (ux, uy) = (a.cos(), a.sin());
        let n0 = out.len();
        let mut rad = lo + 0.5;
        while rad < hi {
            let c = cell_of((ux * rad, uy * rad));
            rad += 1.0;
            if !seen.insert(c) {
                continue;
            }
            if self.world.planet.core.as_ref().is_some_and(|k| k.holds(c.0, c.1)) {
                continue;
            }
            let m = self.world.material(c.0, c.1);
            if m == VACUUM {
                continue;
            }
            if self.world.planet.mats.get(m).state == State::Liquid {
                // (Never under a pool: the column is left whole.)
                out.truncate(n0);
                return;
            }
            out.push(c);
        }
    }

    /// What breaking these cells costs (E): what a cutter spends cutting
    /// them (its upkeep over the cutting time); loose ground is free.
    fn maw_energy(&self, cells: &[(i64, i64)]) -> f64 {
        let h = &self.eco.harvester;
        let mut e = 0.0;
        for c in cells {
            if self.loose.contains(c) {
                continue;
            }
            let mat = self.world.planet.mats.get(self.world.material(c.0, c.1));
            e += h.upkeep * h.dig_s_for(mat.hardness) / h.cargo_kg.max(1.0) * mat.density;
        }
        e
    }
}
