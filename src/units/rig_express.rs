//! Express couriers (Benjamin, 28 Dec: "Cover areas of high traffic where
//! Haulers are struggling to keep up with demand.  A stream of couriers that
//! visit waiting batches of cutters, grabs material, and heads up.  It's
//! purpose is to help even our demand spikes for haulage.")
//!
//! A flow, never couriers one by one (the cutters' rule): the rig is the
//! stream's anchor, a funnel's foot on the ground over the hot flock. Each
//! second it goes to the flocks whose cutters stand waiting for a hauler
//! (`SlotFlock::waiting`), takes their loads (booked off the flock as a
//! hauler takes them, `slot_deliver`), and the column carries them up to the
//! mother swarm, where they are booked in as a hauler's load is when it
//! unloads (hauler.rs, `HaulerState::Lifting`). What is aloft stays on its
//! way (`transit`) until it is in. The stream costs energy by the tonne
//! lifted, from the swarm's store.
//!
//! States: 1 the stream standing (it slides along the ground to the next hot
//! spot at `express_shift_m_s`).
//!
//! Tiers: Elite reads where a queue is growing (cutters on their way home to
//! a flock with no hauler room count before they wait) and drops straight
//! into a cargo ship when there is one (a shorter climb). Overclocked THROAT:
//! the funnel fuses into a mouth that swallows loads much faster and draws
//! the lift's energy; on a surge it inhales cutters near it (lost, their
//! loads and hulls taken up with the rest), and on a stall it chokes and
//! retches part of what is aloft back onto the ground.
//!
//! `pts` (drawn by game/src/rigs/express.rs): [0] = (kg aloft, credited
//! aloft), [1] = (flocks served, when it last inhaled, game s), [2] = the loads'
//! two main colours (packed RGB + 1; 0 none yet), [3] = (cutters inhaled
//! last time, when it last retched, game s), then where each served flock's
//! cloud waits. `a` kg/s taken, `b` cutters waiting at the
//! served flocks before it took, `c` after, `d` the column's height (m).

use super::*;

impl Sim {
    /// Whether express couriers have work here now (units/hulls.rs builds one only then; a live
    /// flock is already asked for): cutters standing at their flocks with loads, waiting for a
    /// hauler, at least `express_wait_min` of them and a fiftieth of all the cutters out. None
    /// ever wait where the cutters fly their own loads home (the small start,
    /// `seed_swarm.cutters_home`), so none are built there.
    pub(crate) fn express_useful(&self) -> bool {
        if self.eco.seed_swarm.cutters_home {
            return false;
        }
        let waiting = self.slots_waiting() as f64;
        waiting >= self.knob("express_wait_min", 40.0).max(1.0) && waiting >= self.harvesters_alive() as f64 * 0.02
    }
    pub(super) fn express_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        // Upgradeable (the run tree's express branch, data/hulls/express.toml, through `knob`):
        // throughput (cutters' loads taken a second: a kg flow of whatever they carry), hot
        // spots served at once, how fast it moves to a new one, how far its ropes reach, how
        // fast the column climbs, what the lift costs.
        let loads = self.knob("express_loads_s", 12.0) * if oc { 3.0 } else { 1.0 } * pace;
        let loads = (loads + crate::noise::unit(rig_hash(r.seed, self.tick as i64, 30))).floor() as usize;
        let spots = self.knob("express_spots", 2.0).round().max(1.0) as usize + if elite { 1 } else { 0 };
        let shift = self.knob("express_shift_m_s", 20.0) * if elite { 1.25 } else { 1.0 };
        let reach = self.knob("express_reach_m", 140.0);
        let climb = self.knob("express_climb_m_s", 24.0) * if oc { 4.0 } else { 1.0 };
        let e_per_t = self.knob("express_e_per_t", 0.05);
        if r.pts.len() < 4 {
            r.pts = vec![(0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0)];
        }
        let n = self.hubs.len().min(self.slot_flocks.len());
        // Each flock's trouble: cutters waiting with a load (Elite: and those
        // on their way home within 6 s to a flock with no hauler room).
        let soon = self.tick + self.ticks(6.0);
        let mut hot: Vec<(f64, usize)> = Vec::new();
        for h in 0..n {
            if self.flock.get(h).is_none_or(|f| f.dead) {
                continue;
            }
            let f = &self.slot_flocks[h];
            let mut score = f.waiting.len() as f64;
            if elite && self.hauler_at(h).is_none() {
                let coming = f.trips.values().filter(|t| t.kg > 0.0 || !t.stops.is_empty()).filter(|t| t.home_at > self.tick && t.home_at <= soon && t.home_at != u64::MAX).count();
                score += 0.7 * coming as f64;
            }
            if score > 0.0 {
                hot.push((score, h));
            }
        }
        hot.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        // Where it goes: the worst spot, once it is clearly worse than where
        // it stands (a third more and two cutters), so it doesn't dither.
        let here_score: f64 = hot.iter().filter(|(_, h)| dist2(self.site_pos(*h), r.goal) < 40.0 * 40.0).map(|x| x.0).sum();
        if let Some(&(s, h)) = hot.first() {
            if s > here_score * 1.33 + 2.0 {
                let p = self.dock_pos(h, self.pick_dock(h, self.site_pos(h)));
                r.goal = p;
            }
        }
        // The foot slides along the ground to it.
        let a = r.pos.1.atan2(r.pos.0);
        let ga = r.goal.1.atan2(r.goal.0);
        let rr = len(r.pos).max(1.0);
        let d = ang_dist(a, ga) * rr;
        let step = shift * pace.max(0.25);
        let mut da = ga - a;
        if da > std::f64::consts::PI {
            da -= std::f64::consts::TAU;
        } else if da < -std::f64::consts::PI {
            da += std::f64::consts::TAU;
        }
        let na = if d <= step { ga } else { a + da.signum() * step / rr };
        r.pos = self.rig_ground(na);
        if da.abs() > 1e-9 {
            r.dir = da.signum();
        }
        r.mark = r.pos;
        let up = self.mother_over(na);
        let height = len(up) - len(r.pos);
        // The column climbs to the mother swarm, or (Elite, with one) to a
        // cargo ship riding the swarm's lower edge (a fifth shorter).
        let ship = r.tier != Tier::Normal && !self.cargo_ships.is_empty();
        let climb_m = height * if ship { 0.8 } else { 1.0 };
        r.d = climb_m;

        // Take the loads off the waiting batches near its foot, worst first.
        let mut budget = loads;
        let mut served: Vec<(f64, f64)> = Vec::new();
        let (mut before, mut after, mut taken) = (0u64, 0u64, 0.0);
        let near: Vec<usize> = hot.iter().map(|x| x.1).filter(|&h| dist2(self.site_pos(h), r.pos) < reach * reach).take(spots).collect();
        for &h in &near {
            let cloud = self.dock_pos(h, self.pick_dock(h, self.site_pos(h)));
            served.push(cloud);
            before += self.slot_flocks[h].waiting.len() as u64;
            while budget > 0 {
                let Some(i) = self.slot_flocks[h].waiting.pop() else { break };
                let Some(trip) = self.slot_flocks[h].trips.remove(&i) else {
                    self.slot_flocks[h].idle.push(i);
                    continue;
                };
                budget -= 1;
                taken += trip.kg;
                r.pts[0].0 += trip.kg;
                r.pts[0].1 += trip.cr;
                // (Off the flock as into a hauler: slot_deliver's books.)
                self.window_delivered += trip.kg;
                if let Some(f) = self.flock.get_mut(h) {
                    f.filled += trip.kg;
                }
                self.slot_flocks[h].idle.push(i);
                self.slot_clouds_changed = true;
            }
            after += self.slot_flocks[h].waiting.len() as u64;
        }
        r.a = taken;
        r.b = before as f64;
        r.c = after as f64;
        r.worked_kg += taken;

        // THROAT: on a surge it inhales cutters near the mouth (lost; hull
        // and load go up with the rest, booked); on a stall it chokes and
        // retches some of what is aloft back onto the ground round it.
        if oc && self.tick < r.surge_until && pace > 0.0 {
            let mouth = (r.pos.0 + up_of(r.pos).0 * 14.0, r.pos.1 + up_of(r.pos).1 * 14.0);
            let most = 1 + (rig_hash(r.seed, self.tick as i64, 31) % 3) as usize;
            let near = self.slots_near(mouth, 26.0, most);
            let scrap = self.world.planet.mats.id("drone-scrap").ok();
            if !near.is_empty() {
                r.pts[3].0 = near.len() as f64;
            }
            for (h, i, p) in near {
                let (body, load) = self.slot_take(h, i, p, false);
                if let Some(s) = scrap {
                    self.transit.add_composition(&self.world.planet.mats.elements, &self.world.planet.mats.get(s).composition, body);
                    self.mats_add(s, body);
                }
                r.pts[0].0 += body + load;
                r.pts[0].1 += body + load;
                r.harmed += 1;
                r.pts[1].1 = self.time();
            }
        }
        if oc && self.tick >= r.surge_until && self.tick < r.stall_until && self.rig_in(r) > 2.0 && r.pts[0].0 > 0.0 {
            // (Once a stall: the first second of it.)
            if self.tick < r.surge_until + self.ticks(1.0) {
                let frac = 0.15 + 0.15 * crate::noise::unit(rig_hash(r.seed, self.tick as i64, 33));
                let kg = r.pts[0].0 * frac;
                let cr = r.pts[0].1 * frac;
                let u = up_of(r.pos);
                let side = if rig_hash(r.seed, self.tick as i64, 34) & 1 == 0 { 1.0 } else { -1.0 };
                let vel = (u.0 * 14.0 - u.1 * side * 18.0, u.1 * 14.0 + u.0 * side * 18.0);
                let at = (r.pos.0 + u.0 * 10.0, r.pos.1 + u.1 * 10.0);
                self.spill_cargo(at, kg, vel, rig_hash(r.seed, self.tick as i64, 35));
                r.pts[0].0 -= kg;
                r.pts[0].1 -= cr;
                r.thrown_kg += kg;
                r.pts[3].1 = self.time();
            }
        }

        // The column delivers: what is aloft comes in over the climb's
        // seconds (each second its share), booked as a hauler's unload. Full
        // holds (units/cargo.rs): it waits, as the haulers do.
        let (aloft, cr_aloft) = r.pts[0];
        if aloft > 0.0 && !self.storage_full() {
            let t = (climb_m / climb.max(1.0)).max(1.0);
            let mut kg = aloft / t;
            // What lifting it costs: a tonne's g times height at the body's pull (rigs.rs
            // `rig_lift_cost`) over the couriers' efficiency, never less than the flat handling
            // rate; THROAT three times that (the accuracy critic, 28 Dec: Normal paid a seventh
            // of the lift on a big body, THROAT 60% of it). Only from spare energy, through
            // `rig_pay`.
            let eff = self.knob("express_lift_eff", 0.8).clamp(0.05, 1.0);
            let per_t = (self.rig_lift_cost(1000.0, climb_m) / eff).max(e_per_t) * if oc { 3.0 } else { 1.0 };
            let spare = (self.energy - self.energy_floor()).max(0.0);
            if per_t > 0.0 {
                kg = kg.min(spare / per_t * 1000.0);
            }
            if kg > 0.0 && self.rig_pay(kg / 1000.0 * per_t) {
                let cr = cr_aloft * kg / aloft;
                self.express_unload(kg, cr);
                r.pts[0] = (aloft - kg, cr_aloft - cr);
            }
        }
        r.pts.truncate(4);
        r.pts[1].0 = served.len() as f64;
        // The two main materials of the first served flock's loads (for the
        // blocks the couriers carry): packed RGB.
        if let Some(&h) = near.first() {
            if let Some(mx) = self.flock_mix.get(h).copied() {
                let mut m: Vec<(crate::materials::MatId, f32)> = mx.iter().copied().filter(|e| e.1 > 0.0).collect();
                m.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
                let pack = |id: crate::materials::MatId| {
                    let c = self.world.planet.mats.get(id).colour;
                    ((c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32) as f64 + 1.0
                };
                if let Some(a) = m.first() {
                    r.pts[2] = (pack(a.0), m.get(1).map_or(pack(a.0), |b| pack(b.0)));
                }
            }
        }
        r.pts.extend(served);
        if std::env::var_os("DFT_RIGDBG").is_some() {
            let all = self.slots_waiting();
            eprintln!(
                "  express waiting at its flocks {} -> {} (all {}), took {:.0} kg, aloft {:.0} kg, column {:.0} m{}, hot spots {}, pace {:.1}, inhaled {}",
                before,
                after,
                all,
                taken,
                r.pts[0].0,
                climb_m,
                if ship { " (into a cargo ship)" } else { "" },
                hot.len(),
                pace,
                r.harmed
            );
        }
    }

    fn express_unload(&mut self, kg: f64, cr: f64) {
        self.mother_unload(kg, cr);
    }
}

/// Away from the body's centre at `p`.
fn up_of(p: (f64, f64)) -> (f64, f64) {
    let r = len(p).max(1.0);
    (p.0 / r, p.1 / r)
}
