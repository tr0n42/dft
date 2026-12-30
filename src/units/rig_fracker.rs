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
//! climbing back up its bore, 8 walking clear of the field (past its reach and
//! band: it never stands on its own blast; the accuracy critic, 28 Dec), 6 the
//! held beat with every tentacle full (on the lever: `FrackerHold`), then
//! firing them (`fissure_lay`: the fissure charge's detonation and loosening,
//! only round the tentacles), 7 the ground over each tentacle heaving (its top
//! thrown up and aside, on the lever: `FrackerHeave`), the column down to it
//! churned loose and slumping, then watching it go and taking on new tentacles
//! (a courier rope from the mother swarm, drawn), then on to the next field.
//!
//! The charge is a quarry's (the accuracy critic, 28 Dec: the fissure charge's
//! own yield for a 40 m reach, 0.86 kt, threw a 40 m trench; churning without
//! throwing is 0.3-0.6 kg of explosive a cubic metre): `fracker_powder_kg_m3`
//! over the rock it breaks (the band round the tentacles and the column over
//! them, in the game's 1 m slice: about a tonne a field), cast from the
//! stockpile's refined elements as a sapper's conventional charge is (the
//! first recipe it can make; their refining paid the energy it gives back) for
//! `fracker_cast_e_per_kg` of energy (RDX takes about 0.3 MJ/kg more than its
//! elements hold); where none can be made (no oxygen kept, as on most bodies),
//! the swarm's fissure gel, any refined solid with its whole yield charged into
//! it from the store. No charge to be had or paid for, it waits. Its tentacles' rock is
//! crushed where it lies, never vented: a chemical charge turns next to none
//! of it to gas.
//!
//! Tiers: Elite (the heavier nose cone) bores 1.6x as deep without slowing
//! in hard rock, lays two more tentacles and loosens rock two steps harder;
//! Overclocked (CREEP) leaves its fields slumping in slow waves for minutes,
//! spreading past the tentacles and burying cutters where they land.
//!
//! Its points (`pts`, read by the screen, game/src/rigs/fracker.rs): the
//! field's seed, reach and depth, tentacle count and hardest rock, (the top
//! ground's colour as 0xRRGGBB, the charge's kg), the ground over it when it
//! began (as the fissure charge's `fissure_ground`), then CREEP's fields. `goal` is the bore's foot (the tentacles' root),
//! `mark` its mouth, `b` how deep it is, `c` how far its tentacles have
//! crept (s of work; -1 a new field to lay out), `d` when it last fired
//! (game s), `a` the reach.

use super::*;
use super::fissure::{Fissures, FISSURE_GROUND_N, FISSURE_GROUND_SPAN};

/// Where its numbers are in `pts` (see the top).
const FRACK_SEED: usize = 0;
const FRACK_SHAPE: usize = 1;
const FRACK_N: usize = 2;
const FRACK_COLOUR: usize = 3;
const FRACK_GROUND: usize = 4;
const FRACK_CREEP: usize = FRACK_GROUND + FISSURE_GROUND_N / 2;
/// A CREEP field's three points: its middle on the ground; when it began and
/// its next wave (game s); how far out its waves have got (m) and when the
/// last one rolled (game s).
const CREEP_REC: usize = 3;
/// Its shaft is this many cells either side of its middle.
const SHAFT_HALF: i64 = 2;
/// Its spool belly is this far behind its nose tip (m; game/src/rigs/fracker.rs).
const SPOOL_M: f64 = 11.5;
/// It fires from this far past its field's reach and band (m).
const CLEAR_M: f64 = 10.0;
/// Seconds it watches its blast, then takes on new tentacles.
const AFTER_S: f64 = 8.0;

impl Sim {
    /// Whether a fracker has work here now (units/hulls.rs builds one only then; a live flock is
    /// already asked for): a field fits under the flocks (the ground there stands more than a bore
    /// and a reach over the core), most of the rock they work is soft enough for its tentacles to
    /// churn (none harder than its hardest; loose ground and liquid it can't help), and a charge
    /// could be cast from the stockpile now (a conventional recipe, or the fissure gel from any
    /// refined solid). Its own numbers, as researched.
    pub(crate) fn fracker_useful(&self) -> bool {
        let reach = self.knob("fracker_reach_m", 40.0);
        let bore_m = self.knob("fracker_depth_m", 20.0) * if self.eco.hulls.get("fracker").is_some_and(|h| h.elite) { 1.6 } else { 1.0 };
        let hardest = (self.knob("fracker_hardest", 4.0) + if self.eco.hulls.get("fracker").is_some_and(|h| h.elite) { 2.0 } else { 0.0 }).clamp(1.0, 254.0) as u8;
        let floor = self.frack_floor(bore_m, reach);
        // (It comes down over the busiest flock, as rigs do: a field must fit there, or it would
        // only go back up.)
        let live = self.live_sites();
        let Some(&busiest) = live.iter().max_by_key(|&&h| (self.slot_flocks.get(h).map_or(0, |f| f.n), std::cmp::Reverse(h))) else { return false };
        let p = self.site_pos(busiest);
        if len(self.rig_ground(p.1.atan2(p.0))) < floor {
            return false;
        }
        let (mut fits, mut soft, mut all) = (0usize, 0usize, 0usize);
        for h in live.into_iter().take(12) {
            let p = self.site_pos(h);
            let g = self.rig_ground(p.1.atan2(p.0));
            if len(g) < floor {
                continue;
            }
            fits += 1;
            // (The rock a field's band would churn: a few cells down its middle.)
            let up = unit_of(g);
            for z in [2.0, 5.0, 8.0, 12.0] {
                let c = cell_of((g.0 - up.0 * z, g.1 - up.1 * z));
                if self.loose.contains(&c) {
                    continue;
                }
                let hd = self.rig_hardness(c);
                if hd == 0 {
                    continue;
                }
                all += 1;
                if hd <= hardest {
                    soft += 1;
                }
            }
        }
        if fits == 0 || all == 0 || soft * 2 < all {
            return false;
        }
        // (Not while the cutters wait on their haulers: churned ground only fills holds faster,
        // and the swarm builds no cutters while loads wait. Tutorial 0, one drop-off point a
        // flock, has a fifth to a half of its cutters waiting most of the run: there it slowed the
        // core by 1-2 minutes in three seeds of four, 30 Dec. Now and over the run so far.)
        if self.cutters_wait_on_haulers(self.knob("fracker_wait_max", 0.12)) {
            return false;
        }
        // (A tonne's charge, as a field takes: can the stockpile cast it?)
        let els = &self.world.planet.mats.elements;
        let cast = self.eco.units.sapper.charge.iter().any(|ch| {
            let comps: Vec<(&crate::recipes::Component, f64)> = ch.make.iter().map(|c| (c, c.kg * 1000.0)).collect();
            self.stock.plan_refined(els, &comps).is_some()
        });
        let gel = crate::recipes::Component { name: "fissure gel".to_string(), kg: 1.0, of: Vec::new() };
        cast || self.stock.plan_refined(els, &[(&gel, 1000.0)]).is_some()
    }

    /// For one the swarm built: its next field from `want` (an angle round the body) on, a reach
    /// at a time its way (`dir`), up to six, the first with no cutters working over it: the ground
    /// just ahead of a flock, churned before the cutters get there (a field fired under a flock
    /// wrecks a few to a dozen and a half of them: 200-300 a run, 30 Dec). Over working flocks all
    /// the way, `want` (on a 1 km body the flocks cover nearly all of it: it seldom finds any).
    fn frack_field(&self, want: f64, dir: f64, reach: f64, band: f64) -> f64 {
        for k in 0..6 {
            let na = want + dir * k as f64 * reach / len(self.rig_ground(want)).max(1.0);
            let g = self.rig_ground(na);
            if len(g) < self.frack_floor(0.0, reach) {
                break;
            }
            if self.slots_near(g, reach + band, 1).is_empty() {
                return na;
            }
        }
        want
    }

    /// Whether the cutters stand waiting on their haulers more than `share` of the time (the
    /// run so far, as slot-seconds), or half as much again of them now.
    pub(super) fn cutters_wait_on_haulers(&self, share: f64) -> bool {
        let (all, _, waiting, _) = self.slot_busy();
        let run = if all > 0.0 { waiting / all } else { 0.0 };
        let now = self.slots_waiting() as f64 / self.harvesters_alive().max(1) as f64;
        if std::env::var_os("DFT_HULLDBG").is_some() {
            eprintln!("hull useful? t {:.0} cutters waiting {:.3} now, {:.3} over the run", self.time(), now, run);
        }
        run > share || now > 1.5 * share
    }

    /// The lowest ground a field still fits over (m from the middle): a bore and a reach over the
    /// core (or the middle), and a little room. Below it the body is all but eaten: nothing to
    /// frack (and a field laid through the middle has no up).
    fn frack_floor(&self, bore_m: f64, reach: f64) -> f64 {
        self.world.planet.core.as_ref().map_or(0.0, |k| k.radius_m) + bore_m + reach + 10.0
    }
    pub(super) fn fracker_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        let now = self.time();
        // Upgradeable (the run tree's TENTACLES, through `knob`: the live tuning times the
        // branch's factor of the same name): count, reach, burrow speed; how deep, how hard the
        // rock they take, how wide they churn; how long they take to creep out, its walk, its
        // rest after a field.
        let reach = (self.knob("fracker_reach_m", 40.0) as f32) as f64;
        let n = (self.knob("fracker_tentacles", 6.0).round().max(1.0) + if elite { 2.0 } else { 0.0 }) as usize;
        let bore_m = self.knob("fracker_depth_m", 20.0) * if elite { 1.6 } else { 1.0 };
        let burrow = self.knob("fracker_burrow_mps", 2.5);
        let hardest = (self.knob("fracker_hardest", 4.0) + if elite { 2.0 } else { 0.0 }).clamp(1.0, 254.0) as u8;
        let band = self.knob("fracker_band_m", 3.5);
        let spread_s = self.knob("fracker_spread_s", 6.0);
        let walk = self.knob("fracker_walk_mps", 5.0);
        let after_s = self.knob("fracker_rest_s", AFTER_S);
        if oc {
            self.fracker_creep(r, now);
        }
        let a = r.pos.1.atan2(r.pos.0);
        // Nothing left to frack (the body all but eaten down to its core): back up to the
        // mother swarm. One the swarm built leaves once no field fits under it; one summoned in
        // the sandbox only once its bore's foot would reach the middle (a field laid there has no
        // up: the fissure job divided by nothing, 30 Dec), as before otherwise.
        let floor = if self.hull_on("fracker") { self.frack_floor(bore_m, reach) } else { self.world.planet.core.as_ref().map_or(0.0, |k| k.radius_m) + SPOOL_M + 6.0 };
        if matches!(r.state, 1 | 2) && len(r.pos) < floor {
            r.done = true;
            return;
        }
        match r.state {
            1 => {
                // Where it landed is its first field; one the swarm built (landing over the
                // busiest flock) walks on to ground no flock is working first.
                if self.hull_on("fracker") {
                    let na = self.frack_field(a, r.dir, reach, band);
                    if ang_dist(na, a) * len(r.pos).max(1.0) > 1.0 {
                        r.mark = self.rig_ground(na);
                        self.rig_set(r, 2);
                        return;
                    }
                }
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
                let step = walk * pace;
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
                    // (The top ground's colour, for the ground heaved over the tentacles on screen;
                    // the charge's kg once it is cast.)
                    let up0 = unit_of(r.mark);
                    let top = cell_of((r.mark.0 - up0.0 * 1.5, r.mark.1 - up0.1 * 1.5));
                    let m = self.world.material(top.0, top.1);
                    let col = if m == VACUUM { [120, 104, 88] } else { self.world.planet.mats.get(m).colour };
                    r.pts.push((((col[0] as u32) << 16 | (col[1] as u32) << 8 | col[2] as u32) as f64, 0.0));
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
                    // (Out, it steps off its bore's mouth, and walks clear of the field.)
                    let rr = len(r.mark).max(1.0);
                    r.pos = self.rig_ground(r.mark.1.atan2(r.mark.0) + r.dir * 4.0 / rr);
                    self.rig_set(r, 8);
                }
            }
            8 => {
                // Clear of its field before it fires: past the reach and the band, its fuse hose
                // paying out behind it to the bore's mouth (the screen's).
                let rr = len(r.mark).max(1.0);
                let ga = r.mark.1.atan2(r.mark.0) + r.dir * (reach + band + CLEAR_M) / rr;
                let step = walk * pace;
                let d = ang_dist(a, ga) * rr;
                let mut da = ga - a;
                da = da.sin().atan2(da.cos());
                let na = if d <= step { ga } else { a + da.signum() * step / rr };
                r.pos = self.rig_ground(na);
                if d <= step || self.rig_in(r) > 40.0 {
                    self.rig_set(r, 6);
                }
            }
            6 => {
                // The held beat (every tentacle full, pulsing faster: the screen's), as long as the
                // lever says, then it fires them, its charge cast from the stockpile.
                let g = self.rig_ground(a);
                if (len(g) - len(r.pos)).abs() > 1.5 {
                    r.pos = g;
                }
                let hold = 1.0 * crate::spectacle::factor(|k, d| self.world.tune.get(k, d), crate::spectacle::Part::FrackerHold);
                if pace <= 0.0 || self.rig_in(r) + 1e-6 < hold {
                    return;
                }
                if let Some((f, seed, ground, n, depth, hardest)) = self.fracker_shape(r) {
                    let paths = f.paths.len();
                    let cols = self.fracker_columns(&f, band, hardest);
                    let col_m3: f64 = cols.iter().map(|c| c.1).sum();
                    // (The band round each tentacle and branch, in the 1 m slice.)
                    let band_m3: f64 = f.paths.iter().zip(&f.levels).filter(|(_, l)| **l < 2).map(|(p, _)| (p[p.len() - 1].1 - p[0].1).max(0.0) * 2.0 * band).sum();
                    let kg = self.knob("fracker_powder_kg_m3", 0.45).max(0.0) * (band_m3 + col_m3);
                    // (`b`, the bore's depth, is 0 out here: what it has paid toward the charge.)
                    let mut paid = r.b;
                    let cast = self.fracker_cast(kg, &mut paid);
                    r.b = paid;
                    let Some((re, what)) = cast else {
                        if std::env::var_os("DFT_RIGDBG").is_some() {
                            let els = &self.world.planet.mats.elements;
                            let have: Vec<String> = els.list.iter().enumerate().filter(|(i, _)| self.stock.kg[*i] > 0.0).map(|(i, e)| format!("{} {:.0}/{:.0}", e.symbol, self.stock.refined[i], self.stock.kg[i])).collect();
                            eprintln!("  fracker waits for {kg:.0} kg of explosive ({:.0} E paid): store {:.0} E; refined/raw kg: {}", r.b, self.energy, have.join(", "));
                        }
                        if self.rig_in(r) as u64 % 15 == 0 {
                            self.director_log_push("a fracker waits: no explosive can be cast from the stockpile".to_string());
                        }
                        return;
                    };
                    let kt = kg * re / 1e6;
                    if let Some(p) = r.pts.get_mut(FRACK_COLOUR) {
                        p.1 = kg;
                    }
                    self.fissure_lay(f, seed, ground, n, depth as f32, hardest, band, kt);
                    r.d = now;
                    r.c = 0.0;
                    if std::env::var_os("DFT_RIGDBG").is_some() {
                        eprintln!("  fracker fires {paths} tentacles reach {:.0} depth {depth:.1} hardest {hardest}: {kg:.0} kg of {what} ({:.4} kt) for {band_m3:.0} m3 of band and {col_m3:.0} m3 over it, {} columns; cutters on trips within a reach {} / two {}; blast kills so far {}", r.a, kt, cols.len(), self.slots_near(r.mark, r.a + band, 9999).len(), self.slots_near(r.mark, 2.0 * r.a, 9999).len(), self.units.blast_kills);
                    }
                    self.director_log_push(format!("a fracker fires {paths} tentacles ({:.1} t of {what})", kg / 1000.0));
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
                // (Where it stands, clear of the field; it follows the ground only once it has
                // gone a few metres.)
                let g = self.rig_ground(a);
                if (len(g) - len(r.pos)).abs() > 1.5 {
                    r.pos = g;
                }
                // The heave, the second after the detonation has run: the ground over each
                // tentacle thrown up and aside, the column down to it churned loose (it slumps
                // as loose rubble does).
                if r.c == 0.0 && self.rig_in(r) >= 0.5 {
                    r.c = 1.0;
                    if let Some((f, _, _, _, _, hardest)) = self.fracker_shape(r) {
                        self.fracker_heave(r, &f, band, hardest);
                    }
                }
                if self.rig_in(r) >= after_s && pace > 0.0 {
                    // On to fresh ground, past this field's reach from its bore.
                    let rr = len(r.mark).max(1.0);
                    let step = reach * (2.2 + 0.4 * crate::noise::unit(rig_hash(r.seed, self.tick as i64, 0xF1E1)));
                    let mut na = r.mark.1.atan2(r.mark.0) + r.dir * step / rr;
                    if self.hull_on("fracker") {
                        na = self.frack_field(na, r.dir, reach, band);
                    }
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

    /// The ground over a field's tentacles (and branches), a metre of it at a time along the
    /// surface: each metre's angle round the body and how deep its tentacle runs under it (m), the
    /// shallowest there, in order along the ground.
    fn fracker_columns(&self, f: &Fissures, band: f64, hardest: u8) -> Vec<(f64, f64)> {
        let g0 = len(f.mouth()).max(1.0);
        let mut cols: std::collections::BTreeMap<i64, f64> = std::collections::BTreeMap::new();
        let mut near = g0;
        for (i, path) in f.paths.iter().enumerate() {
            if f.levels[i] >= 2 || path.len() < 2 {
                continue;
            }
            for w in path.windows(2) {
                let ((p, _), (q, _)) = (w[0], w[1]);
                let steps = ((q.0 - p.0).hypot(q.1 - p.1) / 0.8).ceil().max(1.0) as usize;
                for k in 0..steps {
                    let t = k as f64 / steps as f64;
                    let x = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                    let a = x.1.atan2(x.0);
                    near = self.ground_from(a, true, near);
                    let deep = near - len(x);
                    if deep <= 0.0 {
                        continue;
                    }
                    let key = (a * g0).round() as i64;
                    let e = cols.entry(key).or_insert(deep);
                    *e = e.min(deep);
                }
            }
        }
        let _ = (band, hardest);
        cols.into_iter().map(|(k, d)| (k as f64 / g0, d)).collect()
    }

    /// A charge of `kg` cast from the stockpile's refined elements, the first of the sappers'
    /// conventional recipes it can make, its casting energy paid: its strength in kg of TNT a kg,
    /// and its name. With none to be made (most bodies' stockpiles keep no oxygen: the volatiles
    /// go), the swarm's own fissure gel (the fissure charge's flowing explosive, Benjamin, 28 Nov):
    /// its mass any refined solid, its whole yield charged into it from the store
    /// (`fracker_gel_e_per_kg`: a kilogram of TNT's 4.2 MJ). None (nothing taken) if neither can be
    /// had or paid for yet: the energy is paid as the store has it, a step at a time, into `paid`
    /// (a starved store never holds a whole charge's worth at once), the mass taken when it is all
    /// paid.
    fn fracker_cast(&mut self, kg: f64, paid: &mut f64) -> Option<(f64, String)> {
        if kg <= 0.0 {
            return Some((1.0, "nothing".to_string()));
        }
        let cast_e = kg * self.knob("fracker_cast_e_per_kg", 0.1).max(0.0);
        let found = {
            let els = &self.world.planet.mats.elements;
            self.eco.units.sapper.charge.iter().find_map(|ch| {
                let comps: Vec<(&crate::recipes::Component, f64)> = ch.make.iter().map(|c| (c, c.kg * kg)).collect();
                self.stock.plan_refined(els, &comps).map(|t| (t, ch.re, ch.name.clone(), cast_e))
            })
        };
        let found = found.or_else(|| {
            let gel = crate::recipes::Component { name: "fissure gel".to_string(), kg: 1.0, of: Vec::new() };
            let e = cast_e + kg * self.knob("fracker_gel_e_per_kg", 1.05).max(0.0);
            self.stock.plan_refined(&self.world.planet.mats.elements, &[(&gel, kg)]).map(|t| (t, 1.0, "fissure gel".to_string(), e))
        });
        let (take, re, name, e) = found?;
        let owe = (e - *paid).max(0.0);
        let now = owe.min(self.energy.max(0.0));
        if now > 0.0 && self.rig_pay(now) {
            *paid += now;
        }
        if *paid + 1e-9 < e {
            return None;
        }
        *paid = 0.0;
        self.stock_spent += self.stock.take(&take);
        Some((re, name))
    }

    /// The heave (see the top): over each metre of ground above a tentacle, the column down to
    /// it (less half the band, which the charge loosened) churned loose, no harder than its
    /// hardest; its top cell thrown up as high as the lever says and aside, mostly away from the
    /// field's middle, in clumps of two metres. All booked: loosened rock stays where it is, thrown
    /// rock lands as rubble.
    fn fracker_heave(&mut self, r: &mut Rig, f: &Fissures, band: f64, hardest: u8) {
        let cols = self.fracker_columns(f, band, hardest);
        let get = |k: &str, d: f64| self.world.tune.get(k, d);
        let heave_m = self.knob("fracker_heave_m", 6.0) * crate::spectacle::factor(get, crate::spectacle::Part::FrackerHeave);
        let fall = 9.8 * crate::spectacle::factor(get, crate::spectacle::Part::RigFall);
        let g = (self.world.planet.real_surface_gravity() + fall).max(1e-3);
        let ma = r.mark.1.atan2(r.mark.0);
        let mut loosened = 0usize;
        let mut tops: Vec<(f64, Vec<(i64, i64)>)> = Vec::new();
        for &(a, deep) in &cols {
            let s = self.rig_ground(a);
            let up = unit_of(s);
            let mut top: Vec<(i64, i64)> = Vec::new();
            let to = (deep - 0.5 * band).max(1.0).ceil() as i64;
            for z in 0..to {
                let c = cell_of((s.0 - up.0 * (z as f64 + 0.5), s.1 - up.1 * (z as f64 + 0.5)));
                let h = self.rig_hardness(c);
                if h == 0 || h > hardest || self.frack_core(c) {
                    continue;
                }
                // (Its top two cells thrown where it runs three metres or more under.)
                if top.len() < if deep >= 3.0 { 2 } else { 1 } {
                    top.push(c);
                }
                let m = self.world.material(c.0, c.1);
                if self.rig_loosen(c) {
                    loosened += 1;
                    r.worked_kg += self.world.planet.mats.get(m).density;
                }
            }
            if !top.is_empty() {
                tops.push((a, top));
            }
        }
        let mut thrown = 0.0;
        for (j, pair) in tops.chunks(2).enumerate() {
            let h = rig_hash(r.seed, self.tick as i64, 0x4EA0 + j as i64);
            let a = pair[0].0;
            let s = self.rig_ground(a);
            let up = unit_of(s);
            let side = (-up.1, up.0);
            // (Away from the field's middle mostly; one in four back over it.)
            let mut way = if a > ma { 1.0 } else { -1.0 };
            if crate::noise::unit(h ^ 0x0E) < 0.25 {
                way = -way;
            }
            let hh = heave_m * (0.5 + 0.9 * crate::noise::unit(h));
            let vu = (2.0 * g * hh).sqrt();
            let vs = vu * (0.15 + 0.5 * crate::noise::unit(h ^ 0x5D)) * way;
            let cells: Vec<(i64, i64)> = pair.iter().flat_map(|p| p.1.iter().copied()).collect();
            let from = (s.0 + up.0 * 0.5, s.1 + up.1 * 0.5);
            thrown += self.rig_throw(&cells, from, (up.0 * vu + side.0 * vs, up.1 * vu + side.1 * vs));
        }
        r.thrown_kg += thrown;
        r.worked_kg += thrown;
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  fracker heave: {} columns, {loosened} cells churned loose, {:.0} t thrown {heave_m:.1} m up (g {g:.2})", cols.len(), thrown / 1000.0);
        }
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
