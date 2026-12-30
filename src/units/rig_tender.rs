//! The tender (Benjamin, 28 Dec: "Almost exaclty as described.  it has tiny
//! repair drones that fix and refuel cutters with small lasers."): a field
//! nurse that drains a flock's pooled wear and heat and tops up its energy
//! (docs/design/unit-roster.md).
//!
//! The cutters are statistics (units/slots.rs), so the repair is a rate on
//! the flock under it: its pooled hot wear (`SlotFlock::wear_s`) drained
//! first, then its cohorts made younger (`joined`, what retires them of old
//! age at the hauler), trips' heat bled off, and cutters on their last leg
//! home refuelled, so they don't burn their own load for the trip (the
//! energy comes out of the swarm's store instead: booked as upkeep, as the
//! burn would have been). Mending costs energy too, from the store, and
//! material: worn parts are replaced, not willed back (the accuracy critic,
//! 28 Dec), `tender_kg_per_s` of the stockpile's refined solids for each
//! cutter-second of life mended (a quarter of a 100 kg cutter over its 900 s
//! life), twenty times that for a hauler's. With none to be had it mends
//! nothing. Its belly sacs are its ration: empty, it goes up to the mother
//! swarm and comes back.
//!
//! States: 1 tending (it hangs low over the flock's cloud and drifts after
//! it), 2 up to the mother swarm for its ration, 3 back down.
//!
//! Tiers: Elite tends the heavy hulls too (the flock's haulers' service life,
//! with a cradle arm). Overclocked SURGEON: on its surges the mites bolt wreck
//! parts onto a cohort of working cutters, which tear the ground round them
//! loose far faster; the grafts fail, and cutters fall in sparks.
//!
//! `pts` (drawn by game/src/rigs/tender.rs): [0] = (ration left, ration
//! full), [1] = (when a graft last failed (game s), cutters refuelled this
//! second), [2] = where it failed, [3] = (Elite) the hauler it cradles (or
//! its own place), then up to 12 working cutters near it (the mites'
//! patients). `a` seconds of wear drained this second, `b` trips cooled, `c`
//! the flock's oldest cohort's age after (s), `d` the grafted cohort's size.

use super::*;

/// It hangs this far over the ground (m).
const HOVER_M: f64 = 11.0;

impl Sim {
    /// Whether a tender has work here now (units/hulls.rs builds one only then; a live flock is
    /// already asked for): statistical cutters (units/slots.rs; the mites mend their cohorts'
    /// age and pooled wear) near the end of their lives, past `tender_old` of one, at least 200
    /// of them and `tender_share` of all the flocks' cutters. Young flocks need nothing, so none
    /// is built early in a run, nor on a body eaten before its first cutters grow old.
    pub(crate) fn tender_useful(&self) -> bool {
        let n = self.hubs.len().min(self.slot_flocks.len());
        let (mut old, mut all) = (0.0, 0.0);
        for h in 0..n {
            if self.flock.get(h).is_some_and(|f| !f.dead) {
                old += self.tender_need(h);
                all += self.slot_flocks[h].n as f64;
            }
        }
        old >= 200.0 && old >= self.knob("tender_share", 0.1) * all
    }

    /// The age past which a cutter wants mending, and back to which it is mended: `tender_old`
    /// of a life (ticks).
    fn tender_old(&self) -> u64 {
        self.ticks(self.knob("tender_old", 0.8) * self.eco.harvester.life_s * self.up("drone lifespan"))
    }

    /// What a flock wants mending, in cutters: those past `tender_old` of a life, and its pooled
    /// hot wear counted in whole lives.
    fn tender_need(&self, h: usize) -> f64 {
        let f = &self.slot_flocks[h];
        if f.n == 0 {
            return 0.0;
        }
        let floor = self.tick.saturating_sub(self.tender_old());
        let old = f.joined.iter().take_while(|&&j| j < floor).count() as f64;
        old + f.wear_s / (self.eco.harvester.life_s * self.up("drone lifespan")).max(1.0)
    }
    pub(super) fn tender_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        // Upgradeable (the run tree's tender branch, data/hulls/tender.toml, through `knob`):
        // life mended a cutter a second,
        // the share of a trip's heat bled off a second, the ration, its reach
        // over the flock, the energy a second of life costs, (Elite) a
        // hauler's service mended a second.
        // (The Elite's quicker work is its pace's 1.25 alone: times its own 1.25 as well it
        // mended 1.56 times as fast; the game-flow critic, 28 Dec.)
        let mend = self.knob("tender_mend_s", 3.0) * pace;
        let kg_per_s = self.knob("tender_kg_per_s", 0.028).max(0.0);
        let cool = (self.knob("tender_cool", 0.25) * pace).clamp(0.0, 0.9);
        let ration = self.knob("tender_ration_e", 1500.0) * if elite { 1.5 } else { 1.0 };
        let reach = self.knob("tender_reach_m", 70.0);
        let e_per_s = self.knob("tender_e_per_s", 0.004);
        let hull_s = self.knob("tender_hull_s", 15.0);
        if r.pts.len() < 4 {
            r.pts = vec![(ration, ration), (0.0, 0.0), (0.0, 0.0), r.pos];
        }
        let a = r.pos.1.atan2(r.pos.0);
        match r.state {
            1 => {
                // The flock to tend, its cloud where the mites work. Built by the swarm (its
                // sheet switched on, units/hulls.rs): the one with the most mending wanted for
                // the way there (`tender_pick`); else, as summoned to watch, the nearest with
                // cutters within 600 m.
                let n = self.hubs.len().min(self.slot_flocks.len());
                let hull = self.hull_on("tender");
                let best = if hull {
                    self.tender_pick(r).map(|h| (0.0, h))
                } else {
                    (0..n)
                        .filter(|&h| self.flock.get(h).is_some_and(|f| !f.dead) && self.slot_flocks[h].n > 0)
                        .map(|h| (dist2(self.site_pos(h), r.pos), h))
                        .filter(|x| x.0 < 600.0 * 600.0)
                        .min_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)))
                };
                let Some((_, h)) = best else {
                    if std::env::var_os("DFT_RIGDBG").is_some() {
                        let near: Vec<String> = (0..n).map(|h| format!("{h}: n {} at {:.0} m{}", self.slot_flocks[h].n, dist2(self.site_pos(h), r.pos).sqrt(), if self.flock.get(h).is_some_and(|f| f.dead) { " dead" } else { "" })).take(8).collect();
                        eprintln!("  tender: no flock to tend (hubs {}, slot flocks {}, live {:?}; {})", self.hubs.len(), self.slot_flocks.len(), self.live_sites(), near.join(", "));
                    }
                    self.tender_drift(r, a, a);
                    return;
                };
                let cloud = self.dock_pos(h, self.pick_dock(h, self.site_pos(h)));
                r.goal = cloud;
                // Hang over where its cutters work (the middle of those out
                // near the flock), else over the cloud, drifting after it.
                let work = self.slots_near(cloud, 150.0, 40);
                let ga = if work.len() >= 4 {
                    let (sx, sy) = work.iter().fold((0.0, 0.0), |acc, x| (acc.0 + x.2.0, acc.1 + x.2.1));
                    sy.atan2(sx)
                } else {
                    cloud.1.atan2(cloud.0)
                };
                self.tender_drift(r, a, ga);
                // (Built by the swarm, its reach is along the ground: the cloud waits up to 120 m
                // over it (the docks' stack) and the workers cut up to 150 m from it, so hanging
                // over them it was out of the cloud's reach for good, mending nothing.)
                let here = r.pos.1.atan2(r.pos.0);
                let over_work = hull && (ang_dist(here, ga).min(ang_dist(here, cloud.1.atan2(cloud.0))) * len(r.pos) < reach);
                if hull {
                    // (Where the flock it tends is, for `tender_pick`'s loyalty; a real place
                    // under it, for the screen's bounds.)
                    r.mark = self.site_pos(h);
                }
                let near = dist2(cloud, r.pos).sqrt() < reach + HOVER_M || over_work;
                let (mut drained, mut cooled, mut fuelled, mut hulls) = (0.0, 0u32, 0u32, 0.0);
                let spare = |s: &Sim| (s.energy - s.energy_floor()).max(0.0);
                if near && pace > 0.0 {
                    let cutters = self.slot_flocks[h].n as f64;
                    // Mending: hot wear first, then age, as far as the ration
                    // and the store go. (Built by the swarm: the old ones' only, below.)
                    let old = self.tender_old();
                    let want = if hull {
                        let floor = self.tick.saturating_sub(old);
                        let n_old = self.slot_flocks[h].joined.iter().take_while(|&&j| j < floor).count() as f64;
                        mend * n_old + self.slot_flocks[h].wear_s.min(mend * cutters)
                    } else {
                        mend * cutters
                    };
                    let can = (r.pts[0].0.min(spare(self)) / e_per_s.max(1e-9)).max(0.0);
                    let mut got = want.min(can);
                    // (As far as the stockpile has parts for: halved till it has.)
                    for _ in 0..6 {
                        if got <= 0.0 || self.tender_parts_ok(got * kg_per_s) {
                            break;
                        }
                        got *= 0.5;
                    }
                    if got > 0.0 && !self.tender_parts_ok(got * kg_per_s) {
                        got = 0.0;
                    }
                    if got > 0.0 {
                        let f = &mut self.slot_flocks[h];
                        let hot = got.min(f.wear_s);
                        f.wear_s -= hot;
                        // (Age mended only as far as the oldest has any: young
                        // cutters need nothing, and cost nothing.)
                        let now = self.tick;
                        let oldest = self.slot_flocks[h].joined.front().map_or(0, |&j| now.saturating_sub(j));
                        let mut aged = 0.0;
                        if hull {
                            // (Built by the swarm, the mites mend only the cutters past
                            // `tender_old` of a life, back to it: the rest would mostly work
                            // out the run anyway, and mending every cohort spent the stockpile's
                            // parts and the store's energy on cutters that weren't retiring.)
                            let floor = now.saturating_sub(old);
                            let n_old = self.slot_flocks[h].joined.iter().take_while(|&&j| j < floor).count();
                            let younger = self.ticks((got - hot) / (n_old.max(1) as f64));
                            for j in self.slot_flocks[h].joined.iter_mut().take(n_old) {
                                let was = *j;
                                *j = (*j + younger).min(floor);
                                aged += (*j - was) as f64 * self.eco.tick_s;
                            }
                        } else {
                            let younger = self.ticks((got - hot) / cutters.max(1.0)).min(oldest);
                            for j in self.slot_flocks[h].joined.iter_mut() {
                                let was = *j;
                                *j = (*j + younger).min(now);
                                aged += (*j - was) as f64 * self.eco.tick_s;
                            }
                        }
                        let got = hot + aged;
                        let e = got * e_per_s;
                        self.spend_energy(crate::energy::Use::Units, e);
                        let kg = self.tender_parts(got * kg_per_s);
                        r.worked_kg += kg;
                        r.pts[0].0 -= e;
                        drained = got;
                    }
                    // Heat bled off every trip of the flock out cutting.
                    for t in self.slot_flocks[h].trips.values_mut() {
                        if t.heat > 0.0 {
                            t.heat *= (1.0 - cool) as f32;
                            cooled += 1;
                        }
                    }
                    // Refuelled: cutters home within the second burn the
                    // store's energy, not their load (slots.rs `slot_tick`'s
                    // burn is the trip's seconds of upkeep).
                    let end = self.tick + self.ticks(1.0);
                    let upkeep = self.eco.harvester.upkeep;
                    let per_kg = self.eco.seed_swarm.processing_energy_per_tonne / 1000.0;
                    let ts = self.eco.tick_s;
                    let mut fuel_e = 0.0;
                    let mut left = r.pts[0].0.min(spare(self));
                    // (Built by the swarm, only from a store over half full: refuelling trades the
                    // store's energy for the load's mass, a loss while energy is short, as it is
                    // through most of tutorial 0, which cost it 18 GJ there for nothing.)
                    if hull && self.energy < 0.5 * self.grid.cap {
                        left = 0.0;
                    }
                    for t in self.slot_flocks[h].trips.values_mut() {
                        if t.stops.is_empty() || t.home_at <= self.tick || t.home_at > end || t.t0 >= t.home_at || t.kg <= 0.0 {
                            continue;
                        }
                        let e = (upkeep * (t.home_at - t.t0) as f64 * ts).min(t.kg * per_kg);
                        if e > left {
                            break;
                        }
                        left -= e;
                        fuel_e += e;
                        t.t0 = t.home_at;
                        fuelled += 1;
                    }
                    if fuel_e > 0.0 {
                        self.spend_energy(crate::energy::Use::Upkeep, fuel_e);
                        r.pts[0].0 -= fuel_e;
                    }
                    // Elite: the heavy hulls, the flock's haulers' service life.
                    r.pts[3] = r.pos;
                    if elite {
                        let life = self.eco.hauler.life_s;
                        let ks: Vec<usize> = (0..self.haulers.len()).filter(|&k| self.haulers[k].alive && self.haulers[k].site == h && self.haulers[k].state == HaulerState::Working).collect();
                        for k in ks {
                            let add = (hull_s * pace).min(life - self.haulers[k].life_left).max(0.0);
                            let e = add * e_per_s * 20.0;
                            if add > 0.0 && e <= r.pts[0].0.min(spare(self)) && self.tender_parts_ok(add * kg_per_s * 20.0) {
                                r.worked_kg += self.tender_parts(add * kg_per_s * 20.0);
                                self.haulers[k].life_left += add;
                                hulls += add;
                                self.spend_energy(crate::energy::Use::Units, e);
                                r.pts[0].0 -= e;
                            }
                            r.pts[3] = self.hauler_pos(k);
                        }
                    }
                }
                r.a = drained;
                r.b = cooled as f64;
                r.c = self.slot_flocks[h].joined.front().map_or(0.0, |&j| self.tick.saturating_sub(j) as f64 * self.eco.tick_s);
                r.pts[1].1 = fuelled as f64;
                // The mites' patients: working cutters near it.
                let pats = self.slots_near(r.pos, 45.0, 12);
                r.pts.truncate(4);
                r.pts.extend(pats.iter().map(|x| x.2));
                r.d = 0.0;
                // SURGEON: on a surge the mites graft wreck parts onto the
                // cohort round it, which tears the ground loose round each
                // (the flock's work, much faster); now and then a graft fails
                // and cutters fall.
                if oc && near && self.tick < r.surge_until {
                    let cohort: Vec<(usize, u32, (f64, f64))> = pats.iter().copied().take(6).collect();
                    r.d = cohort.len() as f64;
                    for (j, &(_, _, p)) in cohort.iter().enumerate() {
                        let mut done = 0;
                        for k in 0..12 {
                            let hh = rig_hash(r.seed, self.tick as i64, (j * 16 + k) as i64);
                            let q = (p.0 + (crate::noise::unit(hh) - 0.5) * 5.0, p.1 + (crate::noise::unit(hh ^ 0x3F) - 0.5) * 5.0);
                            let c = cell_of(q);
                            let m = self.world.material(c.0, c.1);
                            if m != VACUUM && self.rig_loosen(c) {
                                r.worked_kg += self.world.planet.mats.get(m).density;
                                done += 1;
                                if done >= 4 {
                                    break;
                                }
                            }
                        }
                    }
                }
                if oc && near && self.rig_in(r) > 3.0 {
                    let hh = rig_hash(r.seed, self.tick as i64, 77);
                    // (A failure about every 6 s, more on a surge.)
                    let odds = if self.tick < r.surge_until { 0.45 } else { 0.12 };
                    if crate::noise::unit(hh) < odds {
                        if let Some(&(_, _, p)) = pats.get((hh >> 20) as usize % pats.len().max(1)) {
                            let most = 2 + (hh >> 8) as usize % 3;
                            let hurt = self.rig_harm(p, 5.0, most);
                            if hurt > 0 {
                                r.harmed += hurt;
                                r.pts[1].0 = self.time();
                                r.pts[2] = p;
                            }
                        }
                    }
                }
                if std::env::var_os("DFT_RIGDBG").is_some() {
                    let f = &self.slot_flocks[h];
                    eprintln!(
                        "  tender flock {h} n {} wear pool {:.0} s, oldest {:.0} s, mended {:.0} cutter-s, cooled {}, refuelled {}, ration {:.0}/{:.0} E, store {:.0} E (floor {:.0}), patients {}, grafted {}, harmed {}, hull life mended {:.0} s, near {} (cloud {:.0} m), parts {}",
                        f.n,
                        f.wear_s,
                        r.c,
                        drained,
                        cooled,
                        fuelled,
                        r.pts[0].0,
                        r.pts[0].1,
                        self.energy,
                        self.energy_floor(),
                        pats.len(),
                        r.d,
                        r.harmed,
                        hulls,
                        near,
                        dist2(cloud, r.pos).sqrt(),
                        self.tender_parts_ok(kg_per_s * 10.0)
                    );
                }
                if r.pts[0].0 <= r.pts[0].1 * 0.02 {
                    self.rig_set(r, 2);
                }
            }
            2 => {
                // Up for its ration.
                let up = self.mother_over(a);
                let there = approach(&mut r.pos, up, 40.0);
                r.pts.truncate(4);
                if there && self.rig_in(r) > 2.0 {
                    r.pts[0] = (ration, ration);
                    self.rig_set(r, 3);
                }
            }
            3 => {
                let a = r.goal.1.atan2(r.goal.0);
                let g = self.ground_at(a, true) + HOVER_M;
                if approach(&mut r.pos, (a.cos() * g, a.sin() * g), 40.0) {
                    self.rig_set(r, 1);
                }
            }
            _ => self.rig_set(r, 1),
        }
    }

    /// Whether the stockpile's refined solids hold `kg` of parts.
    fn tender_parts_ok(&self, kg: f64) -> bool {
        kg <= 0.0 || self.stock.plan_refined(&self.world.planet.mats.elements, &[(&tender_parts_kind(), kg)]).is_some()
    }

    /// `kg` of parts taken from the stockpile's refined solids (the most plentiful first, as a
    /// fabricator's "anything solid"): the kg taken (0 if it hasn't them).
    fn tender_parts(&mut self, kg: f64) -> f64 {
        if kg <= 0.0 {
            return 0.0;
        }
        let Some(take) = self.stock.plan_refined(&self.world.planet.mats.elements, &[(&tender_parts_kind(), kg)]) else { return 0.0 };
        let got = self.stock.take(&take);
        self.stock_spent += got;
        got
    }

    /// The flock a tender built by the swarm goes to: the most cutters wanting mending
    /// (`tender_need`, at least 20), less for the way there (half at 250 m), the one it tends now
    /// twice (crossing to another costs it a minute of mending). With none, the nearest with
    /// cutters, to wait over.
    fn tender_pick(&self, r: &Rig) -> Option<usize> {
        let n = self.hubs.len().min(self.slot_flocks.len());
        let live = |h: usize| self.flock.get(h).is_some_and(|f| !f.dead) && self.slot_flocks[h].n > 0;
        let worst = (0..n)
            .filter(|&h| live(h))
            .filter_map(|h| {
                let need = self.tender_need(h);
                if need < 20.0 {
                    return None;
                }
                let d = dist2(self.site_pos(h), r.pos).sqrt();
                let here = if dist2(self.site_pos(h), r.mark) < 1.0 { 2.0 } else { 1.0 };
                Some((need * here / (1.0 + d / 250.0), h))
            })
            .max_by(|x, y| x.0.total_cmp(&y.0).then(y.1.cmp(&x.1)));
        worst.map(|x| x.1).or_else(|| (0..n).filter(|&h| live(h)).map(|h| (dist2(self.site_pos(h), r.pos), h)).min_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1))).map(|x| x.1))
    }

    /// It drifts along the ground toward angle `ga` (at most 10 m a second, 30 or the sheet's
    /// `tender_drift_m_s` when the swarm built it), hanging HOVER_M over it.
    fn tender_drift(&mut self, r: &mut Rig, a: f64, ga: f64) {
        let rr = len(r.pos).max(1.0);
        let mut da = ga - a;
        if da > std::f64::consts::PI {
            da -= std::f64::consts::TAU;
        } else if da < -std::f64::consts::PI {
            da += std::f64::consts::TAU;
        }
        let speed = if self.hull_on("tender") { self.knob("tender_drift_m_s", 30.0) } else { 10.0 };
        let step = speed / rr;
        let na = if da.abs() <= step { ga } else { a + da.signum() * step };
        if da.abs() > 1e-6 {
            r.dir = da.signum();
        }
        let g = self.ground_at(na, true) + HOVER_M;
        r.pos = (na.cos() * g, na.sin() * g);
    }
}

/// The parts a tender's mites weld in: anything solid in the refined stockpile.
fn tender_parts_kind() -> crate::recipes::Component {
    crate::recipes::Component { name: "worn parts".to_string(), kg: 1.0, of: Vec::new() }
}
