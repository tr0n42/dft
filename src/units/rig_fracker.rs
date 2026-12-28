//! The fracker (Benjamin, 28 Dec: "It works a lot like the fuel air bomb we
//! have implemented. It buried itself much like the sapper, extends its
//! tentacles acorss a field, then emerges back to the surface, detonating the
//! tentacles to create an explosion that churns the ground up around the
//! tentacles."), built on the fissure charge (units/fissure.rs).
//!
//! States: 1 settling where it landed, 2 walking to its next field, 3
//! burrowing (a shaft as the sapper drills, the spoil spouting out of the
//! hole), 4 creeping its tentacles out sideways under the field
//! (`Fissures::sideways`: the screen draws them from the same numbers), 5
//! climbing back up its bore, 6 the held beat with every tentacle full, then
//! firing them (`fissure_lay`: the fissure charge's detonation, heave,
//! cave-in and loosening, only round the tentacles), 7 watching it go and
//! taking on new tentacles (a courier rope from the mother swarm, drawn),
//! then on to the next field. It survives: it is out before it fires.
//!
//! Tiers: Elite (the heavier nose cone) bores 1.6x as deep without slowing
//! in hard rock, lays two more tentacles and loosens rock two steps harder;
//! Overclocked (CREEP) leaves its fields slumping in slow waves for minutes,
//! spreading past the tentacles and burying cutters where they land.
//!
//! Its points (`pts`, read by the screen, game/src/rigs/fracker.rs): the
//! field's seed, reach and depth, tentacle count and hardest rock, the
//! ground over it when it began (as the fissure charge's `fissure_ground`),
//! then CREEP's fields. `goal` is the bore's foot (the tentacles' root),
//! `mark` its mouth, `b` how deep it is, `c` how far its tentacles have
//! crept (s of work; -1 a new field to lay out), `d` when it last fired
//! (game s), `a` the reach.

use super::*;
use super::fissure::{Fissures, FISSURE_GROUND_N, FISSURE_GROUND_SPAN};

/// Where its numbers are in `pts` (see the top).
const FRACK_SEED: usize = 0;
const FRACK_SHAPE: usize = 1;
const FRACK_N: usize = 2;
const FRACK_GROUND: usize = 3;
const FRACK_CREEP: usize = FRACK_GROUND + FISSURE_GROUND_N / 2;
/// A CREEP field's three points: its middle on the ground; when it began and
/// its next wave (game s); how far out its waves have got (m) and when the
/// last one rolled (game s).
const CREEP_REC: usize = 3;
/// Its shaft is this many cells either side of its middle.
const SHAFT_HALF: i64 = 2;
/// Its spool belly is this far behind its nose tip (m; game/src/rigs/fracker.rs).
const SPOOL_M: f64 = 11.5;
/// Seconds it watches its blast, then takes on new tentacles.
const AFTER_S: f64 = 8.0;

impl Sim {
    pub(super) fn fracker_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        let now = self.time();
        // Upgradeable (the run tree's TENTACLES): count, reach, burrow speed;
        // how deep, how hard the rock they take, how wide they churn.
        let reach = (self.world.tune.get("fracker_reach_m", 40.0) as f32) as f64;
        let n = (self.world.tune.get("fracker_tentacles", 6.0).round().max(1.0) + if elite { 2.0 } else { 0.0 }) as usize;
        let bore_m = self.world.tune.get("fracker_depth_m", 20.0) * if elite { 1.6 } else { 1.0 };
        let burrow = self.world.tune.get("fracker_burrow_mps", 2.5);
        let hardest = (self.world.tune.get("fracker_hardest", 4.0) + if elite { 2.0 } else { 0.0 }).clamp(1.0, 254.0) as u8;
        let band = self.world.tune.get("fracker_band_m", 3.5);
        let spread_s = self.world.tune.get("fracker_spread_s", 6.0);
        if oc {
            self.fracker_creep(r, now);
        }
        let a = r.pos.1.atan2(r.pos.0);
        match r.state {
            1 => {
                // Where it landed is its first field.
                r.mark = self.rig_ground(a);
                r.pos = r.mark;
                self.rig_set(r, 3);
                r.b = 0.0;
                r.c = -1.0;
            }
            2 => {
                // On to the next field, crawling on its hose stubs.
                let rr = len(r.pos).max(1.0);
                let ga = r.mark.1.atan2(r.mark.0);
                let step = 5.0 * pace;
                let d = ang_dist(a, ga) * rr;
                let mut da = ga - a;
                da = da.sin().atan2(da.cos());
                let na = if d <= step { ga } else { a + da.signum() * step / rr };
                r.pos = self.rig_ground(na);
                if d <= step || self.rig_in(r) > 30.0 {
                    r.mark = r.pos;
                    r.b = 0.0;
                    r.c = -1.0;
                    self.rig_set(r, 3);
                }
            }
            3 => {
                let ma = r.mark.1.atan2(r.mark.0);
                if r.c < 0.0 {
                    // A new field: its numbers, and the ground over it as it
                    // is before the bore (the tentacles keep under it).
                    r.mark = self.rig_ground(ma);
                    let fields = r.pts.get(FRACK_N).map_or(0.0, |p| p.1.fract() * 1e3).round() as u64 + 1;
                    let seed = rig_hash(r.seed, fields as i64, 0x7E47);
                    let g = len(r.mark);
                    let span = FISSURE_GROUND_SPAN * reach / g.max(1.0);
                    let mut ground = [0.0f32; FISSURE_GROUND_N];
                    let mut near = g;
                    for (i, gi) in ground.iter_mut().enumerate() {
                        let ai = ma + (i as f64 / (FISSURE_GROUND_N - 1) as f64 - 0.5) * span;
                        near = self.ground_from(ai, true, near);
                        *gi = near as f32;
                    }
                    // (The tentacles hold about half its bore's depth: a shallow field.)
                    let depth = ((bore_m * 0.45) as f32) as f64;
                    let creep: Vec<(f64, f64)> = r.pts.get(FRACK_CREEP..).map(|s| s.to_vec()).unwrap_or_default();
                    r.pts.clear();
                    r.pts.push(((seed & 0xFFFF_FFFF) as f64, (seed >> 32) as f64));
                    r.pts.push((reach, depth));
                    // (Its hardest rock, and the fields it has laid so far in thousandths.)
                    r.pts.push((n as f64, hardest as f64 + fields as f64 * 1e-3));
                    for k in 0..FISSURE_GROUND_N / 2 {
                        r.pts.push((ground[2 * k] as f64, ground[2 * k + 1] as f64));
                    }
                    r.pts.extend(creep);
                    r.a = reach;
                    r.c = 0.0;
                }
                // The shaft: straight down from the mouth, its spoil
                // spouting up out of the hole in clumps and landing round it.
                let up = unit_of(r.mark);
                let side = (-up.1, up.0);
                let mut want = burrow * pace;
                let from = r.b;
                let mut stop = false;
                let mut row = from.floor() as i64;
                let mut cells: Vec<((i64, i64), (i64, i64))> = Vec::new();
                while (row as f64) < from + want && (row as f64) < bore_m {
                    let mut hard = 0u8;
                    for o in -SHAFT_HALF..=SHAFT_HALF {
                        let p = (r.mark.0 - up.0 * (row as f64 + 0.5) + side.0 * o as f64, r.mark.1 - up.1 * (row as f64 + 0.5) + side.1 * o as f64);
                        let c = cell_of(p);
                        let m = self.world.material(c.0, c.1);
                        if m != VACUUM && self.world.planet.mats.get(m).state == State::Liquid {
                            stop = true;
                        }
                        hard = hard.max(self.rig_hardness(c));
                        if !cells.iter().any(|q| q.0 == c) {
                            // (Grouped 2 x 2 by place: compact clumps, not sticks.)
                            cells.push((c, ((o + SHAFT_HALF) / 2, row / 2)));
                        }
                    }
                    if stop {
                        break;
                    }
                    // (Hard rock slows the Normal nose; the Elite's heavier
                    // cone goes through as through soft.)
                    let soft = if elite { 8 } else { 5 };
                    if hard > soft {
                        want /= 1.0 + 0.6 * (hard - soft) as f64;
                    }
                    row += 1;
                }
                let mut thrown = 0.0;
                let mut groups: Vec<((i64, i64), Vec<(i64, i64)>)> = Vec::new();
                for (c, key) in cells {
                    match groups.iter_mut().find(|g| g.0 == key) {
                        Some(g) => g.1.push(c),
                        None => groups.push((key, vec![c])),
                    }
                }
                for (k, (_, clump)) in groups.iter().enumerate() {
                    let h = rig_hash(r.seed, self.tick as i64, 31 + k as i64);
                    let vs = 13.0 + 8.0 * crate::noise::unit(h);
                    let vx = (crate::noise::unit(h ^ 0x51DE) - 0.5) * 18.0;
                    let mouth = (r.mark.0 + up.0 * 1.5, r.mark.1 + up.1 * 1.5);
                    thrown += self.rig_throw(clump, mouth, (up.0 * vs + side.0 * vx, up.1 * vs + side.1 * vx));
                }
                r.thrown_kg += thrown;
                r.worked_kg += thrown;
                r.b = (row as f64).min(bore_m).max(from);
                r.pos = r.mark;
                if stop || r.b >= bore_m - 1e-6 {
                    let d = r.b.max(4.0);
                    r.b = d;
                    // (Its tentacles pay out from the spool belly, behind the
                    // nose: SPOOL_M up from the bore's foot.)
                    let root = (d - SPOOL_M).max(3.0);
                    r.goal = (r.mark.0 - up.0 * root, r.mark.1 - up.1 * root);
                    r.c = 0.0;
                    self.rig_set(r, 4);
                }
            }
            4 => {
                // Its tentacles creeping out (the screen's, from the same shape).
                r.pos = r.mark;
                r.c += pace;
                if r.c >= spread_s {
                    r.c = spread_s;
                    self.rig_set(r, 5);
                }
            }
            5 => {
                // Back up the bore, its hoses left in the ground.
                r.pos = r.mark;
                r.b -= bore_m / 3.0 * pace;
                if r.b <= 0.0 {
                    r.b = 0.0;
                    // (Out, it steps off its bore's mouth onto the ground beside it.)
                    let rr = len(r.mark).max(1.0);
                    r.pos = self.rig_ground(r.mark.1.atan2(r.mark.0) + r.dir * 7.0 / rr);
                    self.rig_set(r, 6);
                }
            }
            6 => {
                // The held beat (every tentacle full, pulsing: the screen's),
                // then it fires them.
                r.pos = self.rig_ground(a);
                if pace <= 0.0 {
                    return;
                }
                if let Some((f, seed, ground, n, depth, hardest)) = self.fracker_shape(r) {
                    let paths = f.paths.len();
                    self.fissure_lay(f, seed, ground, n, depth as f32, hardest, band);
                    r.d = now;
                    if std::env::var_os("DFT_RIGDBG").is_some() {
                        eprintln!("  fracker fires {paths} tentacles reach {:.0} depth {depth:.1} hardest {hardest}", r.a);
                        if let Some((f2, ..)) = self.fracker_shape(r) {
                            for (i, p) in f2.paths.iter().enumerate() {
                                let deep: Vec<String> = p.iter().step_by(4).map(|q| format!("{:.0}", self.ground_at(q.0.1.atan2(q.0.0), true) - len(q.0))).collect();
                                eprintln!("    path {i} lvl {} pts {} depth under ground now: {}", f2.levels[i], p.len(), deep.join(" "));
                            }
                        }
                    }
                    self.director_log_push(format!("a fracker fires {paths} tentacles"));
                    if oc {
                        // CREEP: this field slumps on for minutes.
                        let c = self.rig_ground(r.mark.1.atan2(r.mark.0));
                        let h = rig_hash(r.seed, self.tick as i64, 0xC4EE);
                        r.pts.push(c);
                        r.pts.push((now, now + 5.0 + 3.0 * crate::noise::unit(h)));
                        r.pts.push((reach * 0.8, -1e9));
                        // (The four latest at most.)
                        while r.pts.len() > FRACK_CREEP + 4 * CREEP_REC {
                            r.pts.drain(FRACK_CREEP..FRACK_CREEP + CREEP_REC);
                        }
                    }
                }
                self.rig_set(r, 7);
            }
            7 => {
                // (On its stubs over the field as it heaves and slumps: it
                // follows the ground only once it has gone a few metres.)
                let g = self.rig_ground(a);
                if (len(g) - len(r.pos)).abs() > 1.5 {
                    r.pos = g;
                }
                if self.rig_in(r) >= AFTER_S && pace > 0.0 {
                    // On to fresh ground, past this field's reach.
                    let rr = len(r.pos).max(1.0);
                    let step = reach * (1.6 + 0.4 * crate::noise::unit(rig_hash(r.seed, self.tick as i64, 0xF1E1)));
                    let na = a + r.dir * step / rr;
                    r.mark = self.rig_ground(na);
                    self.rig_set(r, 2);
                }
            }
            _ => self.rig_set(r, 1),
        }
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  fracker state {} depth {:.1} creep {:.1} pace {:.1} fields {}", r.state, r.b, r.c, pace, (r.pts.len().saturating_sub(FRACK_CREEP)) / CREEP_REC);
        }
    }

    /// The tentacles of the field in its points (see the top): the shape,
    /// its seed, ground, count, depth and hardest rock.
    #[allow(clippy::type_complexity)]
    fn fracker_shape(&self, r: &Rig) -> Option<(Fissures, u64, [f32; FISSURE_GROUND_N], usize, f64, u8)> {
        let (shape, inf, ground) = frack_numbers(&r.pts)?;
        let f = Fissures::sideways(r.goal, shape.1, shape.0, &ground, inf.0, shape.2);
        Some((f, shape.0, ground, inf.0, shape.2, inf.1))
    }

    /// CREEP: each of its fields slumps on in slow waves, a few seconds
    /// apart at random, each further out than the last, the ground at the
    /// wave's front crunched loose and slumping outward over what is there:
    /// cutters there are buried. Never the core.
    fn fracker_creep(&mut self, r: &mut Rig, now: f64) {
        let creep_s = self.world.tune.get("fracker_creep_s", 180.0);
        let reach = r.a.max(10.0);
        let mut i = FRACK_CREEP;
        while i + CREEP_REC <= r.pts.len() {
            let (c, (born, next), (_, _)) = (r.pts[i], r.pts[i + 1], r.pts[i + 2]);
            if now - born > creep_s {
                r.pts.drain(i..i + CREEP_REC);
                continue;
            }
            if now >= next {
                let k = ((now - born) / creep_s).clamp(0.0, 1.0);
                let front = reach * (0.8 + 1.3 * k.sqrt());
                let h = rig_hash(r.seed, self.tick as i64, i as i64);
                let ca = c.1.atan2(c.0);
                let rr = len(c).max(1.0);
                let mut worked = 0.0;
                for (sk, way) in [-1.0f64, 1.0].into_iter().enumerate() {
                    // (The two sides' fronts a little apart: never mirrored.)
                    let x = front * (0.9 + 0.2 * crate::noise::unit(h ^ sk as u64));
                    let p = self.rig_ground(ca + way * x / rr);
                    let u = unit_of(p);
                    let out = (-u.1 * way, u.0 * way);
                    let mut cells = Vec::new();
                    for dx in 0..6 {
                        for dz in 0..3 {
                            let q = (p.0 - out.0 * dx as f64 - u.0 * (dz as f64 + 0.5), p.1 - out.1 * dx as f64 - u.1 * (dz as f64 + 0.5));
                            let cq = cell_of(q);
                            if self.rig_hardness(cq) == 0 || self.loose.contains(&cq) || self.frack_core(cq) {
                                continue;
                            }
                            cells.push(cq);
                        }
                    }
                    // Some slumps outward over what is there; the rest crunches where it lies.
                    let throw_n = cells.len() / 3;
                    for (j, clump) in cells[..throw_n].chunks(4).enumerate() {
                        let hj = rig_hash(h, j as i64, sk as i64);
                        let vo = 3.0 + 3.0 * crate::noise::unit(hj);
                        let vu = 4.0 + 2.0 * crate::noise::unit(hj ^ 0x77);
                        let from = (p.0 + u.0 * 1.0, p.1 + u.1 * 1.0);
                        let kg = self.rig_throw(clump, from, (out.0 * vo + u.0 * vu, out.1 * vo + u.1 * vu));
                        r.thrown_kg += kg;
                        worked += kg;
                    }
                    for &cq in &cells[throw_n..] {
                        let m = self.world.material(cq.0, cq.1);
                        if self.rig_loosen(cq) {
                            worked += self.world.planet.mats.get(m).density;
                        }
                    }
                    // Cutters where it lands are buried, and those scooping
                    // the churned field behind the wave as it slumps.
                    let land = (p.0 + out.0 * 4.0, p.1 + out.1 * 4.0);
                    r.harmed += self.rig_harm(land, 7.0, 3);
                    for k in [0.45, 0.75] {
                        let q = self.rig_ground(ca + way * x * k / rr);
                        r.harmed += self.rig_harm(q, 8.0, 2);
                    }
                }
                r.worked_kg += worked;
                r.pts[i + 1].1 = now + 3.0 + 5.0 * crate::noise::unit(h ^ 0xA5);
                r.pts[i + 2] = (front, now);
                if std::env::var_os("DFT_RIGDBG").is_some() {
                    eprintln!("  fracker creep wave at {front:.0} m: {worked:.0} kg, harmed {}", r.harmed);
                }
            }
            i += CREEP_REC;
        }
    }

    /// Whether cell `c` is the body's core or its Heart (CREEP never harms them).
    fn frack_core(&self, c: (i64, i64)) -> bool {
        (c.0 == 0 && c.1 == 0) || self.world.planet.core.as_ref().is_some_and(|k| {
            let r = k.radius_m + 3.0;
            let (x, y) = (c.0 as f64 + 0.5, c.1 as f64 + 0.5);
            x * x + y * y < r * r
        })
    }
}

/// A fracker's field numbers from its points (see the top): (seed, reach,
/// depth), (tentacles, hardest), its ground. (The screen reads them the
/// same: game/src/rigs/fracker.rs.)
#[allow(clippy::type_complexity)]
fn frack_numbers(pts: &[(f64, f64)]) -> Option<((u64, f64, f64), (usize, u8), [f32; FISSURE_GROUND_N])> {
    if pts.len() < FRACK_CREEP {
        return None;
    }
    let seed = (pts[FRACK_SEED].0 as u64) | ((pts[FRACK_SEED].1 as u64) << 32);
    let (reach, depth) = pts[FRACK_SHAPE];
    let (n, hard) = pts[FRACK_N];
    let mut ground = [0.0f32; FISSURE_GROUND_N];
    for k in 0..FISSURE_GROUND_N / 2 {
        let (g0, g1) = pts[FRACK_GROUND + k];
        ground[2 * k] = g0 as f32;
        ground[2 * k + 1] = g1 as f32;
    }
    Some(((seed, reach, depth), (n as usize, hard.floor() as u8), ground))
}
