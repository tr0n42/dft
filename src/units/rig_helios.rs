//! The helios flock (units/rigs.rs; docs/design/unit-roster.md; Benjamin,
//! 28 Dec: "A supplementary energy generation unit useful on planets with
//! high solar energy, flying around and generating passive energy for the
//! swarm."). A flock of mirror kites in the clear sky over the mother swarm.
//! Each kite charges from the star while it is sunlit; full, it dives to an
//! energy storage ship (game/src/eships.rs draws where they fly; with none
//! built, into the mother swarm), docks and discharges: the energy reaches
//! the reserve only then, as a producer on the grid (`Source::Other`:
//! carried, never beamed).
//!
//! What a kite catches is what falls on it (the accuracy critic, 28 Dec: the
//! old figure was the sunlight four times over, and a kite made some 150
//! times what it could catch). The sunlight with the star overhead is
//! sigma T^4 of the body's day temperature (300 K: 459 W/m2; 394 K is 1 AU's
//! 1361; a 30 K comet almost nothing). A kite is a sail `helios_kite_m`
//! across, its face about 0.35 of that squared (32 m: 358 m2), turned to
//! face the star (so it catches the whole flux while the star is up, less
//! within a few degrees of the horizon), and its skin turns `helios_eff` of
//! it into charge. On the dev planet a 60-kite flock makes about 0.74 E/s.
//!
//! The swarm's own flocks (units/hulls.rs, data/hulls/helios.toml, 30 Dec) are built only where a
//! flock's mean over a day pays (`helios_useful`: about 460 K of day with today's kites), and size
//! a kite's hold to the light so it fills in about 30 s (a one-E hold near a bright star left the
//! kites queueing for dives with most of the light unused). The run tree's MIRRORS multiply the
//! kites, their span and their skins through `knob`.
//!
//! States: 1 flocking and charging, 2 folded and roosting (in the body's
//! shadow: on the energy ships' backs), 3 BURNING GLASS (Overclocked).
//!
//! Its fields: `a` the sunlight it works by (0-1 of the full flux), `b` E
//! caught a second (all kites), `c` E delivered so far, `d` the burning
//! glass's hold (0 scattered, 1 one mirror), `goal` the star's direction
//! (a unit vector; 0 none), `mark` where the beam meets the ground (the first
//! solid cell along it), `dir` a sail's span (m); `pts` a kite each: (charge E, when its dive to a ship began,
//! game s; -1 none).
//!
//! Tiers: Elite carries a cell under each kite that banks the day's catch
//! (`helios_cell` times a kite's charge) and goes on delivering it through
//! the night, roosting only when the cells are empty (it no longer makes
//! energy in shadow from nothing). Overclocked BURNING GLASS: in sunlight the
//! flock comes down over the busiest flock and tilts into one ragged mirror;
//! the light it catches (`helios_reflect` of it) falls in one focus that walks
//! over the ground and the courier lanes 40-120 m from it, never on a swarm
//! hull, breaking the rock under it loose at the cutters' price a tonne
//! (rigs.rs `rig_break_cost`, paid by the light, not the store), its skin
//! melting and cooling to glass, scorch round it. The kites in the mirror make
//! no charge meanwhile. Its failure: on a surge the focus sweeps wide and
//! fast, and cutters it crosses burn.

use super::*;
use crate::world::Look;

/// A kite's dive to a ship and back (s), and when in it it discharges.
pub const HELIOS_TRIP_S: f64 = 9.0;
pub const HELIOS_DOCK_AT_S: f64 = 4.5;
/// Stefan-Boltzmann (W/m2/K4).
const SIGMA: f64 = 5.670e-8;
/// A day's mean sunlight on a kite against the full flux: the star up half the day, weaker
/// within six degrees of the horizon (the mean of min(cos / 0.1, 1) over the day is 0.48).
const HELIOS_DAY_SHARE: f64 = 0.48;
/// How long a kite of the swarm's own flocks takes to fill its hold in full sun (s).
const HELIOS_FILL_S: f64 = 30.0;

impl Sim {
    /// Whether a helios has work here now (units/hulls.rs builds one only then; a live flock is
    /// already asked for).
    ///
    /// Only under a star, and only where a flock pays: its mean catch over a whole day (about
    /// `HELIOS_DAY_SHARE` of the lit catch: the star is up half the day, low for part of it),
    /// held back by what its dives can carry, must reach `helios_min_e_s` E/s. With today's
    /// kites that wants a day of about 460 K or more; the run tree's MIRRORS bring it lower.
    pub(crate) fn helios_useful(&self) -> bool {
        self.helios_mean_e_s(self.hull_spec("helios").is_some_and(|h| h.elite)) >= self.knob("helios_min_e_s", 2.0)
    }

    /// What a flock would deliver over a whole day here (E/s, a mean), for its useful rule.
    pub fn helios_mean_e_s(&self, elite: bool) -> f64 {
        let Some(sun) = &self.world.planet.spec.sun else { return 0.0 };
        if sun.day_k <= 0.0 {
            return 0.0;
        }
        let kites = self.knob("helios_kites", 60.0).max(1.0).floor();
        let span = self.knob("helios_kite_m", 32.0).max(1.0);
        let eff = self.knob("helios_eff", 0.3).clamp(0.0, 1.0);
        let lit_catch = SIGMA * sun.day_k.powi(4) * 0.35 * span * span * eff / 4.0e6;
        let full = self.helios_hold(lit_catch, elite);
        // (At most a third of the kites dive at once, each a trip; Elite two more and its cells
        // bank the day's catch into the night.)
        let most = (kites / 3.0).floor().max(2.0) + if elite { 2.0 } else { 0.0 };
        let carry = most * full / HELIOS_TRIP_S;
        let caught = kites * lit_catch;
        if elite { (caught * HELIOS_DAY_SHARE).min(carry) } else { caught.min(carry) * HELIOS_DAY_SHARE }
    }

    /// What a kite carries before it dives (E): `helios_kite_cap`, times the Elite's cell. The
    /// swarm's own flocks (its hull switched on by the meta tree) size the hold to the light, so
    /// a kite fills in about `HELIOS_FILL_S` (near a bright star a one-E hold left the kites
    /// queueing for a dive and most of the light unused: 2.2 E/s where 22 fell on them).
    fn helios_hold(&self, lit_catch: f64, elite: bool) -> f64 {
        let cap = self.knob("helios_kite_cap", 1.0).max(0.01);
        let cap = if self.hull_on("helios") { cap.max(lit_catch * HELIOS_FILL_S) } else { cap };
        if elite { cap * self.knob("helios_cell", 3.0).max(1.0) } else { cap }
    }
    pub(super) fn helios_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        // Upgradeable (the run tree's MIRRORS): kites in the flock, how wide each sail is, what
        // its skin turns into charge, what a kite carries before it dives, the Elite's cell (in
        // kites' charges), its clearance over the mother swarm's top edge.
        let kites = self.knob("helios_kites", 60.0).max(1.0) as usize;
        let span = self.knob("helios_kite_m", 32.0).max(1.0);
        let area = 0.35 * span * span;
        let eff = self.knob("helios_eff", 0.3).clamp(0.0, 1.0);
        let clear = self.world.tune.get("helios_alt_m", 12.0);
        let now = self.tick as f64 * self.eco.tick_s;
        // (A kite's hold: the full sunlight's catch sizes it for the swarm's own flocks.)
        let sun_k = self.world.planet.spec.sun.as_ref().map_or(0.0, |s| s.day_k);
        let cap = self.helios_hold(SIGMA * sun_k.powi(4) * area * eff / 4.0e6, false);
        let full = self.helios_hold(SIGMA * sun_k.powi(4) * area * eff / 4.0e6, elite);
        // (The sail's span for the screen rides in `dir`: the flock has no facing.)
        r.dir = span;
        while r.pts.len() < kites {
            // (Each kite starts part charged, so the dives are staggered from the first.)
            let k = r.pts.len() as i64;
            r.pts.push((cap * crate::noise::unit(rig_hash(r.seed, k, 7)), -1.0));
        }
        r.pts.truncate(kites);
        let a = r.pos.1.atan2(r.pos.0);
        // The sunlight: sigma T^4 of the day temperature, while the star is up over the flock.
        let (flux, high) = match (&self.world.planet.spec.sun, self.world.planet.sun_dir(now)) {
            (Some(sun), Some((sx, sy))) => (SIGMA * sun.day_k.powi(4), (a.cos() * sx + a.sin() * sy).max(0.0)),
            _ => (0.0, 0.0),
        };
        // (Each kite turns its face to the star: the whole flux while it is up, less within about
        // six degrees of the horizon, where the ground's shadow and the air take it.)
        let lit = (high / 0.1).min(1.0);
        r.a = lit;
        r.goal = self.world.planet.sun_dir(now).filter(|_| flux > 0.0).unwrap_or((0.0, 0.0));
        let catch = flux * area * eff * lit / 4.0e6;
        // Where it flies: in the clear sky over the mother swarm, wandering along it (burning,
        // low over the busiest flock).
        let site = self.helios_site();
        let burning = oc && site.is_some() && flux * lit > 30.0;
        let (ga, fly_r) = if burning {
            let (sa, _) = site.unwrap_or((a, 0.0));
            let rr = len(r.pos).max(1.0);
            let ga = sa + 60.0 * (crate::noise::fbm(r.seed, now / 50.0, 0.5, 2) * 2.0 - 1.0) / rr;
            (ga, self.ground_at(ga, true).max(self.ground_at(a, true)) + self.world.tune.get("helios_glass_h", 75.0))
        } else {
            let m = &self.mother;
            let rr = len(r.pos).max(1.0);
            let ga = m.centre + (m.half * 0.5).min(150.0 / rr) * (crate::noise::fbm(r.seed, now / 40.0, 0.5, 2) * 2.0 - 1.0) * 2.0;
            (ga, self.helios_top_edge() + clear + 18.0)
        };
        let to = (ga.cos() * fly_r, ga.sin() * fly_r);
        let far = (to.0 - r.pos.0).hypot(to.1 - r.pos.1);
        approach(&mut r.pos, to, (18.0 * pace.max(0.4)).max(far * 0.2).min(60.0));
        // Roosting: in the shadow (the Elite only once its cells are spent).
        let banked = r.pts.iter().any(|p| p.0 > 0.05 * cap || p.1 >= 0.0);
        let roost = lit <= 0.0 && !(elite && banked);
        let state = if burning { 3 } else if roost { 2 } else { 1 };
        if state != r.state {
            if state == 2 {
                // Folding up for the night on the ships' backs: what they hold goes in.
                let e: f64 = r.pts.iter().map(|p| p.0).sum();
                self.make_energy(crate::energy::Source::Other, e);
                r.c += e;
                for p in r.pts.iter_mut() {
                    *p = (0.0, -1.0);
                }
            }
            self.rig_set(r, state);
        }
        let mut made = 0.0;
        let mut delivered = 0.0;
        if r.state == 1 || r.state == 3 {
            // Charging (not while they are one mirror: the light goes to the focus); the full ones
            // dive in turn (at most a few at once). At night the Elite's dive with what they banked.
            let charging = r.state == 1 || r.d < 0.5;
            let night = lit <= 0.0;
            let most = (r.pts.len() / 3).max(2) + if elite { 2 } else { 0 };
            let mut diving = r.pts.iter().filter(|p| p.1 >= 0.0).count();
            for i in 0..r.pts.len() {
                let (mut q, mut t0) = r.pts[i];
                if t0 >= 0.0 {
                    if now - t0 >= HELIOS_DOCK_AT_S && q > 0.0 {
                        self.make_energy(crate::energy::Source::Other, q);
                        delivered += q;
                        q = 0.0;
                    }
                    if now - t0 >= HELIOS_TRIP_S {
                        t0 = -1.0;
                    }
                } else {
                    if charging {
                        let add = catch.min(full - q).max(0.0);
                        q += add;
                        made += add;
                    }
                    let go = if night { q > 0.05 * cap } else { q >= full - 1e-9 };
                    if go && diving < most {
                        t0 = now;
                        diving += 1;
                    }
                }
                r.pts[i] = (q, t0);
            }
        }
        r.c += delivered;
        if r.state == 3 {
            let light = flux * area * r.pts.len() as f64 * lit * self.world.tune.get("helios_reflect", 0.9).clamp(0.0, 1.0) / 4.0e6;
            self.helios_glass(r, pace, light);
        } else {
            r.d = 0.0;
        }
        r.b = made;
        if std::env::var_os("DFT_RIGDBG").is_some() {
            let diving = r.pts.iter().filter(|p| p.1 >= 0.0).count();
            let held: f64 = r.pts.iter().map(|p| p.0).sum();
            eprintln!(
                "  helios sun {:.2} flux {:.0} W/m2 ({} kites of {:.0} m2) catching {:.3} E/s, held {:.2} E, {} diving, delivered {:.2} E now, {:.1} E in all, glass {:.2} focus {:.1},{:.1} broke {:.0} kg in all",
                lit,
                flux,
                r.pts.len(),
                area,
                made,
                held,
                diving,
                delivered,
                r.c,
                r.d,
                r.mark.0,
                r.mark.1,
                r.worked_kg
            );
        }
    }

    /// The mother swarm's top edge (m from the body's centre): its middle line plus the most the
    /// screen's band reaches over it (swarmview.rs `Shape::new` and `at`: half its thickness h is
    /// 30 m, more with what it holds; its middle wanders up to 0.9 h and its half thickness swells
    /// to 1.75 h: 2 h is above all but its highest lumps), so the flock flies clear of it.
    fn helios_top_edge(&self) -> f64 {
        let m = &self.mother;
        let length = (2.0 * m.half * m.radius).max(1.0);
        let held = self.stock.total();
        let room = ((m.radius - self.world.planet.max_radius) * 0.6).max(20.0);
        let thick = 60.0 + (held / (length * 50.0)).min(room);
        m.radius + thick * 0.5 * 2.0
    }

    /// Where the busiest flock works (its direction, and the ground's height there).
    fn helios_site(&self) -> Option<(f64, f64)> {
        let live = self.live_sites();
        let best = live.iter().copied().max_by_key(|&h| (self.slot_flocks.get(h).map_or(0, |f| f.n), std::cmp::Reverse(h)))?;
        let p = self.site_pos(best);
        let a = p.1.atan2(p.0);
        Some((a, self.ground_at(a, true)))
    }

    /// BURNING GLASS: the mirror forms (not while stalled) and its focus walks over the ground
    /// 40-120 m from the flock, never on the Accumulator; the beam stops at the first solid cell.
    /// There `light` E a second (what the mirror catches) breaks rock loose at the cutters' price,
    /// its skin melting (cooling to glass), scorch round it; cutters under it burn. On a surge it
    /// sweeps wide and fast: the failure.
    fn helios_glass(&mut self, r: &mut Rig, pace: f64, light: f64) {
        let now = self.tick as f64 * self.eco.tick_s;
        // The mirror holds except in a stall; it takes a couple of seconds to form.
        let want = if pace <= 0.0 { 0.0 } else { 1.0 };
        r.d += (want - r.d).clamp(-1.0, 0.5);
        let a = r.pos.1.atan2(r.pos.0);
        let rr = len(r.pos).max(1.0);
        // The walk: slow and near (seeded noise, never periodic); on a surge wide and fast.
        let surge = pace > 1.2;
        let (amp, rate) = if surge { (115.0, 0.12) } else { (55.0, 0.025) };
        let w = crate::noise::fbm(r.seed, now * rate, 0.3, 2) * 2.0 - 1.0;
        let mut x = w * amp;
        if surge {
            // (Wild on a surge: it lurches across where the cutters fly, past one of them.)
            let near = self.slots_near(self.rig_ground(a), 150.0, 12);
            if !near.is_empty() {
                let h = rig_hash(r.seed, self.tick as i64, 71);
                let cp = near[(h % near.len() as u64) as usize].2;
                let d = (cp.1.atan2(cp.0) - a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
                x = d * rr + (crate::noise::unit(h ^ 0x72) - 0.5) * 50.0;
            }
        }
        // (Kept 40 m clear of every Accumulator's middle along the ground: never on a swarm hull.)
        for ac in &self.accumulators {
            let d = (ac.a - (a + x / rr) + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            if (d * rr).abs() < 40.0 {
                x -= d.signum() * (40.0 - (d * rr).abs()) * 2.0 + if d == 0.0 { 40.0 } else { 0.0 };
            }
        }
        let ta = a + x / rr;
        let target = self.rig_ground(ta);
        if r.d < 0.5 {
            r.mark = target;
            return;
        }
        // Down the beam to the first solid cell (hills and overhangs in the way take it).
        let (dx, dy) = (target.0 - r.pos.0, target.1 - r.pos.1);
        let dl = dx.hypot(dy).max(1.0);
        let mut hit = None;
        let mut s = 2.0;
        while s < dl + 6.0 {
            let p = (r.pos.0 + dx / dl * s, r.pos.1 + dy / dl * s);
            let c = cell_of(p);
            let m = self.world.material(c.0, c.1);
            if m != VACUUM && self.world.planet.mats.get(m).state != State::Gas {
                hit = Some((c, p));
                break;
            }
            s += 0.7;
        }
        let Some((c0, p0)) = hit else {
            r.mark = target;
            return;
        };
        let last = r.mark;
        r.mark = p0;
        // The spot (2 x 2 round where it meets the ground, the cell under it next): broken loose
        // while the light lasts, at the cutters' price; molten skin cooling to glass in a few seconds.
        let mut budget = light;
        let up = unit_of(p0);
        let side = (-up.1, up.0);
        let mut spot: Vec<(i64, i64)> = vec![c0];
        for (ds, du) in [(1.0, 0.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (0.0, -2.0), (1.0, -2.0), (0.0, -3.0), (1.0, -3.0)] {
            let q = cell_of((p0.0 + side.0 * ds + up.0 * du, p0.1 + side.1 * ds + up.1 * du));
            if !spot.contains(&q) {
                spot.push(q);
            }
        }
        for &q in &spot {
            let m = self.world.material(q.0, q.1);
            if m == VACUUM || self.world.planet.mats.get(m).state == State::Liquid {
                continue;
            }
            let cost = self.rig_break_cost(&[q]);
            if self.loose.contains(&q) || cost > budget {
                if self.world.look(q.0, q.1) != Look::MELT {
                    self.world.set_look(q.0, q.1, Look::GLASS);
                }
                continue;
            }
            budget -= cost;
            if self.rig_loosen(q) {
                r.worked_kg += self.world.planet.mats.get(m).density;
            }
            self.world.set_look(q.0, q.1, Look::MELT);
            let cool = self.ticks(3.0 + 2.0 * crate::noise::unit(rig_hash(r.seed, q.0, q.1)));
            self.melt.push_back((self.tick + cool, q));
        }
        // Scorch round it: the ground's surface a step darker (not where it is molten or glass).
        for ds in [-3.0, -2.0, 2.0, 3.0] {
            let q = cell_of((p0.0 + side.0 * ds - up.0 * 0.5, p0.1 + side.1 * ds - up.1 * 0.5));
            if self.world.material(q.0, q.1) != VACUUM && self.world.look(q.0, q.1) == 0 {
                self.world.set_look(q.0, q.1, Look::SCORCHED);
            }
        }
        // On a surge it sweeps: the ground along its path from where it was a second ago
        // scorched, and the cutters it crosses burn, a few a second (the failure; between surges
        // it walks slowly enough that they keep clear of it).
        let mut hurt = 0;
        let (sx, sy) = (p0.0 - last.0, p0.1 - last.1);
        let sl = sx.hypot(sy);
        if surge && sl > 3.0 && sl < 400.0 {
            let la = last.1.atan2(last.0);
            let da = (p0.1.atan2(p0.0) - la + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            let n = (sl / 3.0).ceil() as i64;
            let most = 6;
            hurt += self.rig_harm(p0, 3.0, 2);
            for k in 1..n {
                let q = self.rig_ground(la + da * k as f64 / n as f64);
                if (hurt as usize) < most {
                    hurt += self.rig_harm(q, 3.0, (most - hurt as usize).min(2));
                }
                let c = cell_of((q.0 - q.0 / len(q).max(1.0) * 0.5, q.1 - q.1 / len(q).max(1.0) * 0.5));
                if self.world.material(c.0, c.1) != VACUUM && self.world.look(c.0, c.1) == 0 {
                    self.world.set_look(c.0, c.1, Look::SCORCHED);
                }
            }
        }
        r.harmed += hurt;
    }
}
