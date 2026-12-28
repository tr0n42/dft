//! The helios flock (units/rigs.rs; docs/design/unit-roster.md; Benjamin,
//! 28 Dec: "A supplementary energy generation unit useful on planets with
//! high solar energy, flying around and generating passive energy for the
//! swarm."). A murmuration of mirror kites over the swarm. Each kite charges
//! from the star while it is sunlit; full, it dives to an energy storage ship
//! (game/src/eships.rs draws where they fly; with none built, into the mother
//! swarm), docks and discharges: the energy reaches the reserve only then, as
//! a producer on the grid (`Source::Other`: carried, never beamed).
//!
//! Its yield falls with the square of the star's distance, worked out from
//! the body's day temperature: an equilibrium temperature falls as the root
//! of the distance, so the distance is (279 K / T)^2 AU and the sunlight
//! 1361 W/m2 x (T / 279 K)^4 (180 K: 2.4 AU, 236 W/m2; a 30 K comet 86 AU,
//! almost nothing), times how high the star stands over the flock.
//!
//! States: 1 flocking and charging, 2 folded and roosting (in the body's
//! shadow: on the energy ships' backs), 3 BURNING GLASS (Overclocked).
//!
//! Its fields: `a` the sunlight it works by (0-1 of a full-sun yield at its
//! distance), `b` E made a second (all kites), `c` E delivered so far, `d`
//! the burning glass's hold (0 scattered, 1 one mirror), `goal` the furnace
//! it focuses on, `mark` where its focus falls; `pts` a kite each: (charge
//! E, when its dive to a ship began, game s; -1 none).
//!
//! Tiers: Elite carries a glowing cell under each kite and works in shadow;
//! Overclocked BURNING GLASS: the flock goes to the Accumulator, tilts into
//! one ragged mirror and focuses the star on its furnace (doubling what it
//! makes while the focus holds), but the focus wanders, glassing the ground
//! and killing the cutters it crosses.

use super::*;

/// A kite's dive to a ship and back (s), and when in it it discharges.
pub const HELIOS_TRIP_S: f64 = 9.0;
pub const HELIOS_DOCK_AT_S: f64 = 4.5;

impl Sim {
    pub(super) fn helios_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        // Upgradeable (the run tree's MIRRORS): kites in the flock, E a kite
        // makes a second in full sun at 1 AU, what a kite carries before it
        // dives, its height over the mother swarm, the Elite's shadow share, the
        // burning glass's gain on the furnace.
        let kites = self.world.tune.get("helios_kites", 60.0).max(1.0) as usize;
        let kite_e = self.world.tune.get("helios_kite_e", 0.4);
        let cap = self.world.tune.get("helios_kite_cap", 12.0).max(0.1);
        let alt = self.world.tune.get("helios_alt_m", 110.0);
        let shadow = self.world.tune.get("helios_shadow", 0.35);
        let glass = self.world.tune.get("helios_glass", 1.0);
        let now = self.tick as f64 * self.eco.tick_s;
        while r.pts.len() < kites {
            // (Each kite starts part charged, so the dives are staggered from the first.)
            let k = r.pts.len() as i64;
            r.pts.push((cap * crate::noise::unit(rig_hash(r.seed, k, 7)), -1.0));
        }
        r.pts.truncate(kites);
        let a = r.pos.1.atan2(r.pos.0);
        let rr = len(r.pos).max(1.0);
        // The sunlight: the distance from the day temperature, the star's height over the flock.
        let (flux, high) = match (&self.world.planet.spec.sun, self.world.planet.sun_dir(now)) {
            (Some(sun), Some((sx, sy))) => {
                let k = sun.day_k / 279.0;
                (1361.0 * k * k * k * k, (a.cos() * sx + a.sin() * sy).max(0.0))
            }
            _ => (0.0, 0.0),
        };
        // (Kites tilt to face the star: a low star still lights them, less
        // as it nears the horizon and the ground's own shadow.)
        let sun = high.sqrt();
        let lit = if elite { sun.max(shadow) } else { sun };
        r.a = lit;
        let per_kite = kite_e * flux / 1361.0 * lit;
        // Where it flies: over the swarm's busiest flock, drifting along it
        // (or, burning, over the Accumulator).
        let acc = self.accumulators.first().map(|ac| (ac.a, ac.foot_r.iter().sum::<f64>() / 4.0));
        let burning = oc && acc.is_some() && sun > 0.05;
        let ga = if burning {
            acc.map_or(a, |x| x.0) + r.dir * 50.0 / rr
        } else {
            // (Over the mother swarm, wandering along it, where the energy ships cruise.)
            let m = &self.mother;
            m.centre + (m.half * 0.5).min(150.0 / rr) * (crate::noise::fbm(r.seed, now / 40.0, 0.5, 2) * 2.0 - 1.0) * 2.0
        };
        // (Over the mother swarm and the energy ships' lanes, which fly over its band, so
        // its kites dive to them; burning, over the Accumulator's back.)
        let fly_r = if burning {
            self.ground_at(ga, true) + self.world.tune.get("helios_furnace_h", 115.0) + 110.0
        } else {
            self.mother_radius() + alt
        };
        let to = (ga.cos() * fly_r, ga.sin() * fly_r);
        let far = (to.0 - r.pos.0).hypot(to.1 - r.pos.1);
        approach(&mut r.pos, to, (18.0 * pace.max(0.4)).max(far * 0.2).min(60.0));
        let roost = lit <= 0.0;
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
        if r.state == 1 || (r.state == 3 && r.d < 0.5) {
            // Charging; the full ones dive in turn (at most a few at once).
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
                    let add = per_kite * pace.max(if oc { 0.0 } else { 1.0 });
                    q = (q + add).min(cap);
                    made += add;
                    if q >= cap && diving < most {
                        t0 = now;
                        diving += 1;
                    }
                }
                r.pts[i] = (q, t0);
            }
        }
        r.c += delivered;
        if r.state == 3 {
            self.helios_glass(r, pace, acc.unwrap_or((a, rr)), glass, &mut made);
        } else {
            r.d = 0.0;
        }
        r.b = made;
        if std::env::var_os("DFT_RIGDBG").is_some() {
            let diving = r.pts.iter().filter(|p| p.1 >= 0.0).count();
            let held: f64 = r.pts.iter().map(|p| p.0).sum();
            eprintln!("  helios sun {:.2} flux {:.0} W/m2 making {:.2} E/s, held {:.1} E, {} diving, delivered {:.1} E now, {:.0} E in all, glass {:.2} focus {:.1},{:.1}", lit, flux, made, held, diving, delivered, r.c, r.d, r.mark.0, r.mark.1);
        }
    }

    /// BURNING GLASS: the mirror forms (not while stalled), its focus on
    /// the Accumulator's furnace wandering; on it, the furnace's output again
    /// as much (`glass` x); off it, the ground under the focus glassed and
    /// the cutters there killed.
    fn helios_glass(&mut self, r: &mut Rig, pace: f64, acc: (f64, f64), glass: f64, made: &mut f64) {
        let now = self.tick as f64 * self.eco.tick_s;
        let fh = self.world.tune.get("helios_furnace_h", 115.0);
        let (aa, ar) = acc;
        let furnace = (aa.cos() * (ar + fh), aa.sin() * (ar + fh));
        r.goal = furnace;
        // The mirror holds except in a stall; it takes a couple of seconds to form.
        let want = if pace <= 0.0 { 0.0 } else { 1.0 };
        r.d += (want - r.d).clamp(-1.0, 0.5);
        if r.d < 0.5 {
            r.mark = furnace;
            return;
        }
        // The wander: a slow drift, wide and fast on a surge (seeded noise, never periodic).
        let amp = if pace > 1.2 { 34.0 } else { 9.0 };
        let wa = crate::noise::fbm(r.seed, now * 0.11, 0.3, 2) * 2.0 - 1.0;
        let wb = crate::noise::fbm(r.seed ^ 0x77, now * 0.13, 1.7, 2) * 2.0 - 1.0;
        let off = (wa * amp, wb * amp * 0.6);
        let up = (aa.cos(), aa.sin());
        let side = (-up.1, up.0);
        if off.0.hypot(off.1) < 7.0 {
            // On the furnace: it makes again what it made.
            let e = self.grid.made_rate[crate::energy::Source::Accumulator as usize] * glass;
            self.make_energy(crate::energy::Source::Other, e);
            r.c += e;
            *made += e;
            r.mark = (furnace.0 + side.0 * off.0 + up.0 * off.1, furnace.1 + side.1 * off.0 + up.1 * off.1);
        } else {
            // Past it, down the beam to the ground: glassed, and the cutters there die.
            let fa = aa + off.0 * 1.6 / ar.max(1.0);
            let g = self.ground_at(fa, true);
            let (u, s) = ((fa.cos(), fa.sin()), (-fa.sin(), fa.cos()));
            r.mark = (u.0 * g, u.1 * g);
            for k in 0..2 {
                for w in -1..=1 {
                    let c = cell_of((u.0 * (g - 0.5 - k as f64) + s.0 * w as f64, u.1 * (g - 0.5 - k as f64) + s.1 * w as f64));
                    if self.world.material(c.0, c.1) != VACUUM {
                        self.world.set_look(c.0, c.1, if k == 0 && w == 0 { crate::world::Look::MELT } else { crate::world::Look::GLASS });
                        r.worked_kg += 1.0;
                    }
                }
            }
            let hurt = self.rig_harm(r.mark, 5.0, 3);
            r.harmed += hurt;
        }
    }
}
