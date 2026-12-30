//! The dowser (Benjamin, 28 Dec: "It applies seismic surveying equipment to
//! reveal more and more of the fog of war in a semicircular pattern,
//! revealing a bit more every time it strikes. Those strikes also loosen
//! grouns nearby kind of like the Tiller does but less effective.")
//!
//! States: 1 rearing its anvil head, 2 the slam and listening after it, 3
//! walking on to a fresh spot once a spot's sounding has reached its range.
//! Each slam sinks the ground under the head a block (the top cells pushed
//! out either side: booked), crunches a few cells under it loose (fewer
//! than the tiller), and sends its wave down and out in a half circle: the
//! fog lifts over it a little further than the last time, further in hard
//! rock than in soft (the screen's fog: game/src/fog.rs through
//! game/src/rigs.rs `charting`). Its reach grows as r0 + k ln N with the
//! slams N at a spot: stacked strikes raise the signal over the noise as the
//! square root of N while the loss grows exponentially with distance, so
//! each slam shows a bit more, less each time (the accuracy critic, 28 Dec).
//! Water carries the wave about as well as firm rock, magma badly. The rock it
//! loosens it pays for at the cutters' rate (`rig_break_cost`), and the lift of
//! the cells it pushes aside; with too little in the store it holds its slam.
//!
//! Tiers: Elite (the listening ear) reaches half as far again and hears the
//! body's Heart or core within three ranges; Overclocked (ECHO) now and
//! then, on a surge (the Overclocked failure fires on its surges: the art
//! director, OC-A), slams so hard one wave lifts the fog over a huge area,
//! and every slam shakes the cutters near it loose to their deaths.
//!
//! What the screen reads: `a` this slam's reach, `b` the last one's, `d`
//! when it struck (game s), `mark` where the head struck; `pts[0..25]` the
//! wave's reach over the half circle under it (angle from straight down,
//! toward the body's anticlockwise way; share of `a`), `pts[25]` (slams at
//! this spot, the struck ground's colour as 0xRRGGBB), `pts[26]` (1 if the
//! Elite hears the Heart, how far it is), `pts[27]` (ECHO: slams since the
//! last); `goal` the Heart.

use super::*;

/// Rays over the half circle the wave's front is worked out on.
pub const DOWSE_RAYS: usize = 25;
/// Its head strikes this far ahead of its middle (m).
const HEAD_AHEAD_M: f64 = 12.0;

/// Its reach at a spot after `k` slams there (m): r0 + gain ln k.
fn dowse_reach(r0: f64, gain: f64, k: f64) -> f64 {
    r0 + gain * k.max(1.0).ln()
}

impl Sim {
    /// Whether a dowser has work here now (units/hulls.rs builds one only then; a live flock is
    /// already asked for).
    pub(crate) fn dowser_useful(&self) -> bool {
        true
    }
    pub(super) fn dowser_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        let now = self.time();
        // Upgradeable (the run tree's SOUNDING): first reach, reach gained
        // (times the log of the slams at a spot), range, cells loosened a slam;
        // the echo's reach.
        let far = if elite { 1.5 } else { 1.0 };
        let r0 = self.world.tune.get("dowser_reach_m", 70.0) * far;
        let gain = self.world.tune.get("dowser_gain_m", 115.0) * far;
        let range = self.world.tune.get("dowser_range_m", 320.0) * far;
        let loosen_n = self.world.tune.get("dowser_loosen", 8.0).max(0.0) as usize;
        let rear_s = 2.0 / self.world.tune.get("dowser_rate", 1.0).max(0.1);
        if r.pts.len() < DOWSE_RAYS + 3 {
            r.pts = vec![(0.0, 1.0); DOWSE_RAYS + 3];
            r.pts[DOWSE_RAYS] = (0.0, 0.0);
            r.pts[DOWSE_RAYS + 1] = (0.0, 0.0);
            r.pts[DOWSE_RAYS + 2] = (0.0, 0.0);
        }
        let a = r.pos.1.atan2(r.pos.0);
        let rr = len(r.pos).max(1.0);
        match r.state {
            1 => {
                self.dowse_stand(r, a);
                r.c += pace;
                if r.c >= rear_s {
                    if self.dowser_strike(r, now, r0, gain, range, loosen_n, oc, elite) {
                        r.c = 0.0;
                        self.rig_set(r, 2);
                    }
                }
            }
            2 => {
                self.dowse_stand(r, a);
                r.c += pace;
                if r.c >= 3.0 {
                    r.c = 0.0;
                    let k = r.pts[DOWSE_RAYS].0;
                    if dowse_reach(r0, gain, k) >= range {
                        // This spot sounded out: on to fresh ground.
                        let step = range * 0.6;
                        let na = a + r.dir * step / rr;
                        r.mark = self.rig_ground(na);
                        self.rig_set(r, 3);
                    } else {
                        self.rig_set(r, 1);
                    }
                }
            }
            3 => {
                let ga = r.mark.1.atan2(r.mark.0);
                let step = 6.0 * pace;
                let d = ang_dist(a, ga) * rr;
                let mut da = ga - a;
                da = da.sin().atan2(da.cos());
                let na = if d <= step { ga } else { a + da.signum() * step / rr };
                r.pos = self.rig_ground(na);
                if d <= step || self.rig_in(r) > 60.0 {
                    r.pts[DOWSE_RAYS].0 = 0.0;
                    r.a = 0.0;
                    r.b = 0.0;
                    self.rig_set(r, 1);
                }
            }
            _ => self.rig_set(r, 1),
        }
    }

    /// One slam (see the top). False if the store can't pay for it (it holds the head up).
    #[allow(clippy::too_many_arguments)]
    fn dowser_strike(&mut self, r: &mut Rig, now: f64, r0: f64, gain: f64, range: f64, loosen_n: usize, oc: bool, elite: bool) -> bool {
        let a = r.pos.1.atan2(r.pos.0);
        let rr = len(r.pos).max(1.0);
        // (Never twice on the very spot: a few metres either way, at random.)
        let ahead = HEAD_AHEAD_M + 5.0 * (crate::noise::unit(rig_hash(r.seed, self.tick as i64, 0xA4EA)) - 0.5);
        let head = self.rig_ground(a + r.dir * ahead / rr);
        r.mark = head;
        let up = unit_of(head);
        let along = (-up.1 * r.dir, up.0 * r.dir);
        let h = rig_hash(r.seed, self.tick as i64, 0xD0E5);
        // The ground under the plate sinks a block: its top cells (the first
        // solid one down each column) pushed out either side, landing as low
        // lips.
        let mut left = Vec::new();
        let mut right = Vec::new();
        for o in -3i64..=3 {
            let top = (0..6).map(|dz| cell_of((head.0 + along.0 * o as f64 - up.0 * (dz as f64 - 1.5), head.1 + along.1 * o as f64 - up.1 * (dz as f64 - 1.5)))).find(|&c| self.rig_hardness(c) > 0);
            let Some(c) = top else { continue };
            if self.dowse_core(c) {
                continue;
            }
            if o < 0 { left.push(c) } else if o > 0 { right.push(c) }
        }
        // A few cells under it to crunch loose (fewer than the tiller's), picked now: what it
        // breaks and lifts is paid for before it strikes.
        let mut near = Vec::new();
        for dz in 1..6i64 {
            for o in -5i64..=5 {
                if (o * o + dz * dz) as f64 > 30.0 {
                    continue;
                }
                let p = (head.0 + along.0 * o as f64 - up.0 * (dz as f64 + 0.5), head.1 + along.1 * o as f64 - up.1 * (dz as f64 + 0.5));
                let c = cell_of(p);
                if self.rig_hardness(c) == 0 || self.loose.contains(&c) || self.dowse_core(c) {
                    continue;
                }
                near.push(c);
            }
        }
        let mut pick = Vec::new();
        for k in 0..near.len() {
            if pick.len() >= loosen_n {
                break;
            }
            let c = near[(rig_hash(h, k as i64, 3) as usize) % near.len()];
            if !pick.contains(&c) {
                pick.push(c);
            }
        }
        let pushed: Vec<(i64, i64)> = left.iter().chain(right.iter()).copied().collect();
        let lift_kg: f64 = pushed.iter().map(|c| { let m = self.world.material(c.0, c.1); if m == VACUUM { 0.0 } else { self.world.planet.mats.get(m).density } }).sum();
        let cost = self.rig_break_cost(&pick) + self.rig_break_cost(&pushed) + self.rig_lift_cost(lift_kg, 2.0);
        if !self.rig_pay(cost) {
            return false;
        }
        let mut thrown = 0.0;
        for (cells, way) in [(left, -1.0), (right, 1.0)] {
            if cells.is_empty() {
                continue;
            }
            let from = (head.0 + along.0 * way * 4.0 + up.0, head.1 + along.1 * way * 4.0 + up.1);
            let v = (along.0 * way * 3.0 + up.0 * 3.0, along.1 * way * 3.0 + up.1 * 3.0);
            thrown += self.rig_throw(&cells, from, v);
        }
        r.thrown_kg += thrown;
        r.worked_kg += thrown;
        let mut loosened = 0;
        for c in pick {
            let m = self.world.material(c.0, c.1);
            if self.rig_loosen(c) {
                r.worked_kg += self.world.planet.mats.get(m).density;
                loosened += 1;
            }
        }
        // Its reach: a little further every slam at this spot, less each time.
        let k = r.pts[DOWSE_RAYS].0 + 1.0;
        r.pts[DOWSE_RAYS].0 = k;
        let reach = dowse_reach(r0, gain, k).min(range);
        r.b = if k <= 1.0 { 0.0 } else { dowse_reach(r0, gain, k - 1.0).min(range) };
        r.a = reach;
        // ECHO: on a surge, one wave over a huge area; and every slam shakes the
        // cutters near it loose.
        let mut echo = false;
        if oc {
            // (On a surge, more likely the longer since the last: never periodic, never long
            // absent; between surges, seldom.)
            let since = r.pts[DOWSE_RAYS + 2].0;
            let odds = if self.tick < r.surge_until { 0.45 + 0.2 * since } else { 0.02 * since };
            if k > 1.0 && crate::noise::unit(h ^ 0xEC40) < odds {
                r.a = self.world.tune.get("dowser_echo_m", 2500.0);
                echo = true;
                r.pts[DOWSE_RAYS + 2].0 = 0.0;
            } else {
                r.pts[DOWSE_RAYS + 2].0 = since + 1.0;
            }
            let (hr, most) = if echo { (50.0, 15) } else { (24.0, 6) };
            r.harmed += self.rig_harm(head, hr, most);
        }
        r.d = now;
        // The wave's front over the half circle: further in hard rock, less
        // through open ground and liquid (seismic speed follows the rock).
        let side = (-up.1, up.0);
        let reach_now = r.a.min(range * 2.0);
        let samples = 24usize;
        for i in 0..DOWSE_RAYS {
            let th = -std::f64::consts::FRAC_PI_2 + std::f64::consts::PI * i as f64 / (DOWSE_RAYS - 1) as f64;
            let dir = (-up.0 * th.cos() + side.0 * th.sin(), -up.1 * th.cos() + side.1 * th.sin());
            let mut sum = 0.0;
            let mut n = 0.0;
            for s in 1..=samples {
                let d = reach_now * s as f64 / samples as f64;
                let c = cell_of((head.0 + dir.0 * d, head.1 + dir.1 * d));
                let m = self.world.material(c.0, c.1);
                // (Open ground: slow; past the ground's top it is sky. Water carries P-waves
                // about as well as firm rock (1.5 km/s, little loss: marine surveys work
                // through it); magma stops S-waves and weakens P-waves: slow.)
                let hv = if m == VACUUM {
                    if th.abs() > 1.2 { continue } else { 1.0 }
                } else {
                    let mat = self.world.planet.mats.get(m);
                    if mat.state == State::Liquid {
                        if mat.freezes_at_k.unwrap_or(0.0) > 600.0 { 1.0 } else { 5.0 }
                    } else {
                        self.rig_hardness(c).max(1) as f64
                    }
                };
                sum += hv;
                n += 1.0;
            }
            let avg = if n > 0.0 { sum / n } else { 4.0 };
            r.pts[i] = (th, 0.7 + 0.6 * (avg / 8.0).clamp(0.0, 1.0));
        }
        // The struck ground's colour, for the blocks jolted along the front.
        let top = cell_of((head.0 - up.0 * 1.5, head.1 - up.1 * 1.5));
        let m = self.world.material(top.0, top.1);
        let col = if m == VACUUM { [120, 104, 88] } else { self.world.planet.mats.get(m).colour };
        r.pts[DOWSE_RAYS].1 = ((col[0] as u32) << 16 | (col[1] as u32) << 8 | col[2] as u32) as f64;
        // The Elite's ear: the Heart (or core) at the middle, heard within
        // three ranges.
        if elite {
            let has = self.world.planet.spec.heart || self.world.planet.core.is_some();
            let dist = len(head) - self.world.planet.core.as_ref().map_or(0.0, |c| c.radius_m);
            let hear = self.world.tune.get("dowser_hear_m", 3.0 * range);
            let heard = has && dist <= hear;
            r.pts[DOWSE_RAYS + 1] = (if heard { 1.0 } else { 0.0 }, dist);
            r.goal = (0.0, 0.0);
        }
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  dowser slam {k:.0}: reach {:.0} (was {:.0}){} thrown {thrown:.0} kg loosened {loosened} paid {cost:.1} E harmed {} heart {:?}; cutters on trips within 25/50/100 m: {}/{}/{}", r.a, r.b, if echo { " ECHO" } else { "" }, r.harmed, r.pts[DOWSE_RAYS + 1], self.slots_near(head, 25.0, 999).len(), self.slots_near(head, 50.0, 999).len(), self.slots_near(head, 100.0, 999).len());
        }
        true
    }

    /// It stands where it is unless the ground under it has gone (its feet
    /// hold over loose rubble and the odd cell taken: no bobbing).
    fn dowse_stand(&self, r: &mut Rig, a: f64) {
        let g = self.rig_ground(a);
        if (len(g) - len(r.pos)).abs() > 3.0 {
            r.pos = g;
        }
    }

    /// Whether cell `c` is the body's core or its Heart (left be).
    fn dowse_core(&self, c: (i64, i64)) -> bool {
        (c.0 == 0 && c.1 == 0) || self.world.planet.core.as_ref().is_some_and(|k| {
            let r = k.radius_m + 2.0;
            let (x, y) = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
            x * x + y * y < r * r
        })
    }
}
