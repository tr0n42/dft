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
//! are lifted and thrown, `rig_throw`); once its tip is over the strip it
//! flings them back past the strip's start, so the benches stay clear. After the last pass it walks on to
//! the next strip.
//!
//! Breaking rock costs energy whoever does it: every cell it breaks draws
//! from the swarm's store what a cutter would spend cutting it
//! (`rig_break_cost`), times `maw_thrift`; and every kg it lifts up the
//! conveyor to the boom's tip pays the lift at the body's pull
//! (`rig_lift_cost`; the accuracy critic, 28 Dec: 22 E/s on an Earth-size
//! world). Loose ground (rubble) is only lifted. Short of energy it waits
//! (state 3).
//!
//! Soft ground (powder, rubble, rock soft as clay) can't stand as a vertical
//! face: when a pass reaches the strip's end, its bench riser and the strip's
//! end wall slump back to 35 degrees where they are soft, the slumped cells
//! falling onto the floor as rubble (`rig_slump`; the accuracy critic: loose
//! layers stand at 30-40 degrees).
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
//! GORGE's overhang breaks off on a surge (its lead then outruns the upper
//! blade); between surges the upper blade takes it before it can fail.
//!
//! What the screen gets (RigView): `a` the floor's depth under its middle
//! (m), `b` cells lifted this second, `c` the lower blade's lead (GORGE, m),
//! `d` the layer (m), `pts` the ground under it every 10 m from its back to
//! its front (21 points), then (pass, s), then (the strip's dry length, the
//! colour of what it lifts, 0xRRGGBB), `mark` the blade's foot.

use super::*;

/// Its length (m): the blade is this far ahead of its middle, the boom's tip
/// as far behind.
const HALF_LEN: f64 = 100.0;
/// The spreader boom's tip over its middle's ground (m).
const BOOM_UP: f64 = 56.0;

impl Sim {
    /// Whether a maw has work here now (units/hulls.rs builds one only then; a live flock is
    /// already asked for): a body big enough for it (its 200 m and a strip in a quarter of the
    /// way round: a pebble would have it scraping its own tail) and, at the busiest flock, a dry
    /// strip of at least `maw_useful_m` with ground over the core at least a layer deep, of rock
    /// the cutters are slow in: on average they would spend `maw_worth_s` or more cutting a cell
    /// of its top layer (they take a loose cell in half a second; soft rock they cut in two or
    /// three is no saving worth a maw).
    pub(crate) fn maw_useful(&self) -> bool {
        let strip = self.knob("maw_strip_m", 300.0);
        let rr = self.world.planet.radius;
        if std::f64::consts::FRAC_PI_2 * rr < strip + 2.0 * HALF_LEN {
            return false;
        }
        let Some(p) = self.rig_site_now() else { return false };
        let a = p.1.atan2(p.0);
        let g = len(p).max(1.0);
        let most = self.world.tune.get("maw_useful_m", 100.0);
        let layer = self.knob("maw_layer_m", 3.0);
        let fits = |sim: &Sim, d: f64| {
            let (dry, med) = sim.maw_strip_from(a + d * HALF_LEN / g, d, g, strip);
            let core = sim.world.planet.core.as_ref().map_or(0.0, |k| k.radius_m);
            dry >= most && med - layer > core && sim.maw_worth(a + d * HALF_LEN / g, d, g, dry, layer) >= sim.knob("maw_worth_s", 4.0)
        };
        fits(self, 1.0) || fits(self, -1.0)
    }

    /// What the cutters would spend cutting a cell of the top `layer` of the strip from `a0`
    /// its way `dir`, `dry` long (s, the mean over solid cells every 10 m; loose cells count as
    /// nothing to save).
    fn maw_worth(&self, a0: f64, dir: f64, rr: f64, dry: f64, layer: f64) -> f64 {
        let hv = &self.eco.harvester;
        let (mut sum, mut n) = (0.0, 0.0);
        let mut k = 0.0;
        while k <= dry {
            let aa = a0 + dir * k / rr;
            let g = self.ground_at(aa, true);
            for d in 0..layer.ceil().max(1.0) as i64 {
                let rad = g - 0.5 - d as f64;
                let c = cell_of((aa.cos() * rad, aa.sin() * rad));
                let m = self.world.material(c.0, c.1);
                if m == VACUUM || self.world.planet.core.as_ref().is_some_and(|k| k.holds(c.0, c.1)) {
                    continue;
                }
                let mat = self.world.planet.mats.get(m);
                if mat.state == State::Liquid || mat.state == State::Gas {
                    continue;
                }
                n += 1.0;
                if !self.loose.contains(&c) && mat.hardness > 0 {
                    sum += hv.dig_s_for(mat.hardness) / hv.cargo_kg.max(1.0) * mat.density;
                }
            }
            k += 10.0;
        }
        if n > 0.0 { sum / n } else { 0.0 }
    }

    /// Where a hull built now would be sent: over the flock with the most cutters working (as
    /// rigs.rs `rig_site`).
    fn rig_site_now(&self) -> Option<(f64, f64)> {
        let live = self.live_sites();
        let best = live.iter().copied().max_by_key(|&h| (self.slot_flocks.get(h).map_or(0, |f| f.n), std::cmp::Reverse(h)))?;
        Some(self.site_pos(best))
    }
    pub(super) fn maw_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        // Upgradeable (its run-tree branch, units/hulls.rs `knob`): layer depth, push speed,
        // strip length, passes a strip, cells it can break a second (its power), what breaking
        // costs, how fast it reverses and how fast it walks ground already under its floor.
        let layer = self.knob("maw_layer_m", 3.0) * if elite { self.world.tune.get("maw_elite_layer", 1.7) } else { 1.0 };
        let push = self.knob("maw_push_m_s", 6.0);
        let strip = self.knob("maw_strip_m", 300.0);
        let bench = self.world.tune.get("maw_bench_m", 10.0);
        let passes = self.knob("maw_passes", 6.0).max(1.0) as u32;
        let power = self.knob("maw_power_cells", 60.0) * pace;
        let thrift = self.knob("maw_thrift", 1.0) * if elite { 0.8 } else { 1.0 };
        let reverse = self.knob("maw_reverse", 2.0).max(0.1);
        let walk = self.knob("maw_walk", 1.0).max(1.0);
        // (The share of what its blade breaks carried up the conveyor; the rest is left loose in
        // windrows where it lay. All of it by default; the run tree's WINDROWS lower it.)
        let heap = 1.0 - self.knob("maw_convey", 1.0).clamp(0.0, 1.0);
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
                // (The boom's tip, the height everything it lifts climbs to: over its middle's
                // ground now, near enough for the whole second.)
                let tip_r = self.maw_ride(r, at_s(s - HALF_LEN), g0) + BOOM_UP;
                let mut k = 0.0;
                // (The push's budget this second: a metre of ground scraped spends 1, a metre
                // with nothing over its floor 1/`walk`: its blade up over ground already taken.)
                let mut used = 0.0;
                while used < want && s + k < strip {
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
                    // Breaking (loose ground free) and lifting it all up to the boom's tip.
                    let mut e = self.rig_break_cost(&col) * thrift;
                    for c in &col {
                        if heap > 0.0 && maw_heaped(r.seed, *c, heap) {
                            // (Left in its windrow: broken, not lifted.)
                            continue;
                        }
                        let m = self.world.material(c.0, c.1);
                        let h = tip_r - len(mid(*c));
                        e += self.rig_lift_cost(self.world.planet.mats.get(m).density, h);
                    }
                    if self.energy - (e_need + e) < self.energy_floor() && e > 0.0 {
                        starved = true;
                        break;
                    }
                    e_need += e;
                    used += if col.is_empty() { 1.0 / walk } else { 1.0 };
                    cells.extend(col);
                    k += 1.0;
                    reached = s + k;
                }
                if e_need > 0.0 && !self.rig_pay(e_need) {
                    // (Checked above against the floor kept back; never short here.)
                    starved = true;
                }
                // The colour of what it lifts, for the conveyor and the spoil on screen.
                if !cells.is_empty() {
                    let mut sum = [0.0f64; 3];
                    let n = cells.len().min(24);
                    for j in 0..n {
                        let c = cells[j * cells.len() / n];
                        let rgb = crate::render::colour(&self.world.planet, self.world.material(c.0, c.1), c.0, c.1);
                        for q in 0..3 {
                            sum[q] += rgb[q] as f64;
                        }
                    }
                    let packed = ((sum[0] / n as f64) as u32) << 16 | ((sum[1] / n as f64) as u32) << 8 | (sum[2] / n as f64) as u32;
                    if let Some(p) = r.pts.get_mut(22) {
                        p.1 = packed as f64;
                    }
                }
                s = reached;
                // Up the conveyor and out of the boom: spoil thrown back off its tip.
                let mid_a = at_s(s - HALF_LEN);
                let mg = self.maw_ride(r, mid_a, g0);
                let up = (mid_a.cos(), mid_a.sin());
                let along = (-up.1 * r.dir, up.0 * r.dir);
                let tip = (up.0 * (mg + BOOM_UP) - along.0 * HALF_LEN, up.1 * (mg + BOOM_UP) - along.1 * HALF_LEN);
                // (Where the tip is along the strip; once it is over the strip it flings the spoil
                // back past the strip's start, so the benches stay clear and the next pass doesn't
                // take it again: the accuracy critic, 28 Dec.)
                let s_tip = s - 2.0 * HALF_LEN;
                let g_eff = (self.world.planet.real_surface_gravity() + 9.8 * crate::spectacle::factor(|k, d| self.world.tune.get(k, d), crate::spectacle::Part::RigFall)).max(1e-3);
                let t_fall = (2.0 * BOOM_UP / g_eff).sqrt();
                // (Its windrows: what isn't conveyed (`maw_convey`) is left loose where it lay for
                // the cutters: spoil poured from the boom onto heaps the cutters are eating crushes
                // them as it slides, 1,400 more cutters on a 500 m stony shard, 30 Dec.)
                let conveyed: Vec<(i64, i64)> = if heap > 0.0 {
                    let mut up_belt = Vec::with_capacity(cells.len());
                    for &c in &cells {
                        if maw_heaped(r.seed, c, heap) {
                            let m = self.world.material(c.0, c.1);
                            if self.rig_loosen(c) {
                                r.worked_kg += self.world.planet.mats.get(m).density;
                            }
                        } else {
                            up_belt.push(c);
                        }
                    }
                    up_belt
                } else {
                    cells.clone()
                };
                let tip_seen = self.bodies.shown(cell_of(tip));
                for (j, clump) in conveyed.chunks(8).enumerate() {
                    let h = rig_hash(r.seed, self.tick as i64, 0x70 + j as i64);
                    // (Out of the hopper and down: a pour, heaping under the tip.)
                    let pour = (0.5 + 2.5 * crate::noise::unit(h)) * crate::spectacle::factor(|k, d| self.world.tune.get(k, d), crate::spectacle::Part::MawSpew);
                    let past = s_tip + 20.0 + 15.0 * crate::noise::unit(h ^ 0x5);
                    let back = if past > 0.0 { pour.max(past / t_fall) } else { pour };
                    let lift = -1.0 - crate::noise::unit(h ^ 0x3);
                    let vel = (-along.0 * back + up.0 * lift, -along.1 * back + up.1 * lift);
                    // (Out of sight, set down where its fall from the tip ends: rigs.rs reckons a
                    // throw's arc from the ground, so a pour from 56 m up would land straight under
                    // the tip, on the strip the next pass takes again, heaping where the cutters
                    // work it.)
                    let (from, vel) = if tip_seen {
                        (tip, vel)
                    } else {
                        let ta = tip.1.atan2(tip.0) - r.dir * back * t_fall / len(tip).max(1.0);
                        (self.rig_ground(ta), (0.0, 0.0))
                    };
                    let kg = self.rig_throw(clump, from, vel);
                    r.thrown_kg += kg;
                    r.worked_kg += kg;
                }
                lifted = cells.len();
                if oc && lead > 0.0 && s > start && pace > 1.5 {
                    // GORGE's overhang on a surge: the ground over the lower blade's
                    // slot, between the two blades, has nothing under it and the upper
                    // blade can't reach it this second. It breaks off and falls.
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
                    // The pass is done: its soft faces slump back.
                    self.maw_relax(r, a0, dir, g0, start, floor, strip);
                    if pass + 1 >= passes {
                        // The strip is done: on to the next, beyond its end.
                        let na = at_s(strip + 30.0 + HALF_LEN);
                        let full = self.knob("maw_strip_m", 300.0);
                        let (dry, ng) = self.maw_strip_from(na, dir, g0, full);
                        r.pts[22].0 = dry.max(40.0);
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
                s -= reverse * push * pace;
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

    /// A pass done: its bench riser (at `start`) and the strip's end wall (at `strip`) slump back
    /// to 35 degrees where they are soft, the floor `floor` (radius) under both.
    #[allow(clippy::too_many_arguments)]
    fn maw_relax(&mut self, r: &Rig, a0: f64, dir: f64, g0: f64, start: f64, floor: f64, strip: f64) {
        let tan = 35f64.to_radians().tan();
        let at_s = |s: f64| a0 + dir * s / g0;
        let mut riser = Vec::new();
        let mut wall = Vec::new();
        // The riser: soft ground behind `start` over the 35-degree line up from the floor's foot.
        let back = (self.ground_at(at_s(start - 1.0), true) - floor).max(0.0) / tan;
        let mut sk = start - 0.5;
        while sk > start - back - 1.0 && sk > -HALF_LEN {
            self.maw_soft_over(at_s(sk), floor + (start - sk) * tan, &mut riser);
            sk -= 1.0;
        }
        // The end wall: soft ground beyond the strip's end over the same line.
        let out = (self.ground_at(at_s(strip + 1.0), true) - floor).max(0.0) / tan;
        let mut sk = strip + 0.5;
        while sk < strip + out + 1.0 {
            self.maw_soft_over(at_s(sk), floor + (sk - strip) * tan, &mut wall);
            sk += 1.0;
        }
        let n = riser.len() + wall.len();
        if n == 0 {
            return;
        }
        let along = |a: f64| (-a.sin() * dir, a.cos() * dir);
        let fwd = along(at_s(start));
        let kg = self.rig_slump(&riser, (fwd.0 * 0.8, fwd.1 * 0.8)) + {
            let bk = along(at_s(strip));
            self.rig_slump(&wall, (-bk.0 * 0.8, -bk.1 * 0.8))
        };
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  maw {} faces slump: {} riser cells, {} wall cells, {kg:.0} kg", r.id, riser.len(), wall.len());
        }
    }

    /// The soft cells in direction `a` from radius `lo` up to the ground.
    fn maw_soft_over(&self, a: f64, lo: f64, out: &mut Vec<(i64, i64)>) {
        let g = self.ground_at(a, true);
        let mut rad = lo + 0.5;
        while rad < g {
            let c = cell_of((a.cos() * rad, a.sin() * rad));
            if self.rig_soft(c) {
                out.push(c);
            }
            rad += 1.0;
        }
    }

    /// Ground too soft to stand as a steep face: powder, rubble, or rock as soft as clay
    /// (hardness 2 or under). Never liquid, open, or the core.
    pub(super) fn rig_soft(&self, c: (i64, i64)) -> bool {
        let m = self.world.material(c.0, c.1);
        if m == VACUUM || self.world.planet.core.as_ref().is_some_and(|k| k.holds(c.0, c.1)) {
            return false;
        }
        let mat = self.world.planet.mats.get(m);
        if mat.state == State::Liquid || mat.state == State::Gas {
            return false;
        }
        self.loose.contains(&c) || mat.state == State::Powder || mat.hardness <= 2
    }

    /// Cells slumping off a face: each clump of up to 8 lifted where it stands and let go there
    /// at `vel` (m/s, a nudge toward the open side), falling onto what is below as loose rubble
    /// (`rig_throw`: booked cell by cell; no energy, it is the ground's own fall). The kg.
    pub(super) fn rig_slump(&mut self, cells: &[(i64, i64)], vel: (f64, f64)) -> f64 {
        let mut kg = 0.0;
        for clump in cells.chunks(8) {
            let n = clump.len() as f64;
            let p = clump.iter().fold((0.0, 0.0), |a, c| (a.0 + c.0 as f64 + 0.5, a.1 + c.1 as f64 + 0.5));
            kg += self.rig_throw(clump, (p.0 / n, p.1 / n), vel);
        }
        kg
    }
}

/// Whether cell `c` is left in the Maw's windrow (share `heap`, 1 - `maw_convey`), seeded by
/// the cell so a pass and its bill agree.
fn maw_heaped(seed: u64, c: (i64, i64), heap: f64) -> bool {
    heap >= 1.0 || crate::noise::unit(rig_hash(seed ^ 0x3EA9, c.0, c.1)) < heap
}
