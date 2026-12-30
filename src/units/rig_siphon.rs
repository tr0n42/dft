//! The siphon (units/rigs.rs; docs/design/unit-roster.md, the hull after the
//! heat sink; Benjamin, 23 Dec: it "drinks liquids and gas (seas, air, a
//! liquid outer core)"). It settles on the shore of the nearest cool liquid
//! (water, brine, liquid methane: the molten pools are the heat sink's) and
//! drinks it through a jointed proboscis: liquid cells taken out of the sea
//! (mined, booked as a cutter's are), held in its abdomen and carried up to
//! the mother swarm by its own couriers when the abdomen is full (credited as
//! they arrive), so the sea goes down and the cutters can work the floor.
//! With no liquid in reach, on a body with air, its tip opens into a grille
//! and draws the air in (the sim has no air cells: a rate, of the body's
//! oxygen share and nitrogen, or carbon dioxide on an oxygen-free one, taken
//! off the body's finite air, about 4 pi R^2 rho0 H, booked in
//! `units.air_taken_kg`: the accuracy critic, 28 Dec, "air is created from
//! nothing").
//!
//! The swarm's own siphons (its hull switched on by the meta tree, units/hulls.rs) carry a bore
//! stylet too (30 Dec: the proposed "liquid outer core"): with no liquid at the surface in reach
//! it drives the stylet straight down where it stands to the shallowest buried liquid within
//! `siphon_deep_m` of its root (a water pocket, a magma body or layer, the molten outer core once
//! the swarm has eaten down to it; molten is drinkable there, the open pools staying the heat
//! sink's) and drains it outward from the tip, booked as the sea's cells are; drained in reach,
//! it looks again. The stylet is too thin to open the rock it passes (nothing is cut on the way).
//! The run tree (data/hulls/siphon.toml) multiplies its numbers through `knob`.
//!
//! It drinks the sea in a drawdown cone round its tip (the cells standing
//! highest over a cone whose point is the tip go first), so the sea's
//! surface sinks in a dimple that widens as it drinks, not a notch. Suction
//! lifts a liquid only P / (rho g) (about 10 m on Earth, under a metre on the
//! dev planet's thin air), so its stylet carries a pump at the tip; the
//! pumping and its couriers' climb to the mother swarm are paid by g times
//! height (rigs.rs `rig_lift_cost`, `rig_pay`).
//!
//! States: 1 looking for liquid, 2 going to the shore (a low hop), 3
//! drinking, 4 its couriers carrying the abdomen's load up (Normal stops
//! drinking for it).
//!
//! Its fields: `a` the abdomen's fill (0-1), `b` cells (or air t) drunk last
//! second, `c` 0 drinking liquid, 1 air, `d` the fluid's colour (r<<16|g<<8|b),
//! `mark` the proboscis tip, `goal` the shore while going, then the second
//! tip (Elite), `pts` what the abdomen holds: (material, cells), the air as
//! (-1, t), and notes: the ground's rise under it, tail to head over 30 m,
//! as (-2, m), the cutters LUNG flung last as (-3, n) and when (-4, game s),
//! the bore stylet down as (-5, 1);
//! `thrown_kg` what its couriers have delivered.
//!
//! Tiers: Elite has two proboscises and drinks on while its couriers carry
//! (its weakness, stopping to unload, fixed); Overclocked LUNG opens gill
//! slits along its abdomen and breathes the air into itself on its surges, the
//! wind tearing loose ground up and flinging the cutters near it.

use super::*;

/// Its abdomen's front (where the proboscis roots) ahead of its middle (m),
/// and the root's height over the ground.
pub const SIPHON_FRONT_M: f64 = 20.0;
pub const SIPHON_ROOT_H: f64 = 9.0;
/// How far under the ground a liquid must lie for its bore stylet (m): shallower is an open
/// pool, the sea's or the heat sink's.
pub const SIPHON_BURIED_M: f64 = 6.0;
/// The least liquid worth building one for (cells near where it would drink): about a fill.
const SIPHON_WORTH_CELLS: usize = 150;

impl Sim {
    /// Whether a siphon has work here now (units/hulls.rs builds one only then; a live flock is
    /// already asked for).
    ///
    /// Work is a cool liquid at the surface within its seek of the busiest flock, else the
    /// body's air (some left), else (built by the swarm: its hull on) a buried liquid its stylet
    /// reaches from there. A dry, airless body with nothing buried in reach builds none.
    pub(crate) fn siphon_useful(&self) -> bool {
        let Some(a) = self.siphon_site() else { return false };
        if self.world.planet.spec.atmosphere_m > 0.0 && self.siphon_air_left() > 0.0 {
            return true;
        }
        self.siphon_work_at(a, self.knob("siphon_reach_m", 34.0), self.siphon_deep_m(), self.knob("siphon_seek_m", 600.0))
    }

    /// Liquid cells it would drink within `r` m of `at` (buried liquid with `buried`, else the
    /// cool liquid it drinks at the surface).
    fn siphon_count(&self, at: (f64, f64), r: i64, buried: bool) -> usize {
        let c0 = cell_of(at);
        let mut n = 0;
        for dx in -r..=r {
            for dy in -r..=r {
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let c = (c0.0 + dx, c0.1 + dy);
                if if buried { self.siphon_buried(c) } else { self.siphon_drinkable(c) } {
                    n += 1;
                }
            }
        }
        n
    }

    /// Where a siphon comes down: the busiest flock's direction (as rigs.rs sends it).
    fn siphon_site(&self) -> Option<f64> {
        let live = self.live_sites();
        let best = live.iter().copied().max_by_key(|&h| (self.slot_flocks.get(h).map_or(0, |f| f.n), std::cmp::Reverse(h)))?;
        let p = self.site_pos(best);
        Some(p.1.atan2(p.0))
    }

    /// How far under its root its stylet bores for a buried liquid (m; 0 none). Only the swarm's
    /// own siphons (its hull switched on by the meta tree) carry the bore stylet, so one summoned
    /// with the hull off drinks as before; the run tree's DEEP STYLET lengthens it.
    fn siphon_deep_m(&self) -> f64 {
        if self.hull_on("siphon") { self.knob("siphon_deep_m", 220.0).max(0.0) } else { 0.0 }
    }
    pub(super) fn siphon_step(&mut self, r: &mut Rig) {
        let pace = self.rig_pace(r);
        let elite = r.tier != Tier::Normal;
        let oc = r.tier == Tier::Overclocked;
        // Upgradeable (the run tree): how far it looks for liquid, the
        // proboscis's reach out and down, cells drunk a second a proboscis,
        // the abdomen's load, the air drawn a second (kg) and the couriers'
        // time to carry a load up.
        let seek = self.knob("siphon_seek_m", 600.0);
        let reach = self.knob("siphon_reach_m", 34.0);
        let depth = self.knob("siphon_depth_m", 60.0);
        let rate = self.knob("siphon_rate", 12.0);
        // (Its abdomen fills over most of a minute: a gauge that pays off; the cinematic critic.)
        let tank_t = self.knob("siphon_tank_t", 600.0);
        let air_kg = self.knob("siphon_air_kg_s", 2000.0);
        let unload_s = self.knob("siphon_unload_s", 10.0);
        // (Its bore stylet: a buried liquid this far under its root, the liquid outer core's way.)
        let deep = self.siphon_deep_m();
        // The drawdown cone's slope (rise over run; the spectacle lever's `siphon_draw` deepens it).
        let slope = self.world.tune.get("siphon_cone", 0.45) * crate::spectacle::factor(|k, d| self.world.tune.get(k, d), crate::spectacle::Part::SiphonDraw);
        let a = r.pos.1.atan2(r.pos.0);
        let rr = len(r.pos).max(1.0);
        match r.state {
            1 => {
                r.pos = self.rig_ground(a);
                match self.siphon_find(a, rr, seek) {
                    Some((shore, toward)) => {
                        r.dir = toward;
                        // (Its middle a little inland of the shore, the front over the edge.)
                        let sa = shore - toward * (SIPHON_FRONT_M - 4.0) / rr;
                        r.goal = self.rig_ground(sa);
                        r.c = 0.0;
                        r.pts.retain(|p| p.0 != -5.0);
                        self.rig_set(r, 2);
                    }
                    None if deep > 0.0 && [r.dir, -r.dir].into_iter().any(|d| self.siphon_deep_find(a, rr, d, reach, deep).is_some()) => {
                        // Nothing at the surface: a buried liquid under it (a pocket, a magma
                        // layer, the liquid outer core), its stylet bored down to it where it
                        // stands. (Noted as (-5, 1): drawn as the liquid's proboscis, into the ground.)
                        if self.siphon_deep_find(a, rr, r.dir, reach, deep).is_none() {
                            r.dir = -r.dir;
                        }
                        r.c = 0.0;
                        r.pts.retain(|p| p.0 != -5.0);
                        r.pts.push((-5.0, 1.0));
                        self.rig_set(r, 3);
                    }
                    None if deep > 0.0 && self.siphon_deep_near(a, rr, reach, deep, seek).is_some() => {
                        // Drained here: it walks on to the nearest buried liquid within its seek
                        // (rather than going home and another being made for the next).
                        if let Some((na, d)) = self.siphon_deep_near(a, rr, reach, deep, seek) {
                            r.dir = d;
                            r.goal = self.rig_ground(na);
                            r.c = 0.0;
                            r.pts.retain(|p| p.0 != -5.0);
                            r.pts.push((-5.0, 1.0));
                            self.rig_set(r, 2);
                        }
                    }
                    None if self.hull_on("siphon") && self.siphon_far_work(a, rr, reach, deep, seek).is_some() => {
                        // Nothing near: the swarm's own walks toward a flock with liquid by it
                        // (the flock it was made for may have moved on while it was built),
                        // looking again on the way.
                        if let Some(ga) = self.siphon_far_work(a, rr, reach, deep, seek) {
                            r.goal = self.rig_ground(ga);
                            r.dir = if ang_dist(a + 0.01, ga) < ang_dist(a, ga) { 1.0 } else { -1.0 };
                            r.c = 0.0;
                            r.pts.retain(|p| p.0 != -5.0);
                            self.rig_set(r, 2);
                        }
                    }
                    None if self.world.planet.spec.atmosphere_m > 0.0 => {
                        // No liquid in reach: the air, where it stands.
                        r.c = 1.0;
                        r.pts.retain(|p| p.0 != -5.0);
                        self.rig_set(r, 3);
                    }
                    None => {
                        if std::env::var_os("DFT_RIGDBG").is_some() {
                            eprintln!("  siphon finds nothing at a {:.4} r {:.1} (site {:?})", a, rr, self.siphon_site());
                        }
                        r.done = true;
                    }
                }
            }
            2 => {
                // A low hop along the ground to its place (15 m/s).
                let ga = r.goal.1.atan2(r.goal.0);
                let d = ang_dist(a, ga) * rr;
                let step = 15.0 * pace.max(0.3);
                let s = if (ga - a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI >= 0.0 { 1.0 } else { -1.0 };
                let na = if d <= step { ga } else { a + s * step / rr };
                let g = self.rig_ground(na);
                let hop = if d <= step { 0.0 } else { 6.0 };
                let u = unit_of(g);
                r.pos = (g.0 + u.0 * hop, g.1 + u.1 * hop);
                if d <= step || self.rig_in(r) > 60.0 {
                    self.rig_set(r, 3);
                }
            }
            3 | 4 => {
                r.pos = self.rig_ground(a);
                // (The ground's rise from its tail to its head over 30 m, for its legs: a note
                // kept with the abdomen's load as (-2, m).)
                let back = self.ground_at(a - r.dir * 15.0 / rr, true);
                let front = self.ground_at(a + r.dir * 15.0 / rr, true);
                r.pts.retain(|p| p.0 != -2.0);
                r.pts.push((-2.0, (front - back).clamp(-20.0, 20.0)));
                let unloading = r.state == 4;
                let mut drunk = 0.0;
                // Normal stops drinking while its couriers carry; Elite drinks
                // on (one proboscis), Overclocked too, on its surges.
                let straws: usize = if elite { 2 } else { 1 };
                let working = if unloading && !elite { 0 } else if unloading { 1 } else { straws };
                let held_t = self.siphon_held_t(r);
                let room_t = (tank_t - held_t).max(0.0);
                let mut room_t_left = room_t;
                let bored = r.pts.iter().any(|p| p.0 == -5.0);
                if bored {
                    // Buried liquid: the stylet's tip in the pocket, drinking the cells nearest
                    // it; both proboscises (Elite) down the one bore.
                    match self.siphon_deep_find(a, rr, r.dir, reach, deep) {
                        Some(tip) => {
                            r.mark = tip;
                            r.goal = tip;
                            let cells = self.siphon_pocket(tip);
                            let mut n = ((rate * pace).floor() as usize * working).min(cells.len());
                            // (The abdomen's room: it stops drinking once full.)
                            if room_t_left <= 0.0 {
                                n = 0;
                            }
                            if n > 0 {
                                drunk += self.siphon_drink(r, a, &cells[..n], &mut room_t_left, true);
                            }
                        }
                        None => {
                            // Drained within reach: look again (the sea, more buried, or the air).
                            self.rig_set(r, 1);
                            r.b = 0.0;
                            return;
                        }
                    }
                } else if r.c < 0.5 {
                    // Liquid: each proboscis drinks a column of the sea under
                    // its tip, the tip wandering out and back along it.
                    let mut any = false;
                    for k in 0..straws {
                        let t = self.tick as f64 * self.eco.tick_s;
                        let wob = crate::noise::unit(rig_hash(r.seed, (t / 6.0) as i64, k as i64));
                        let off = if k == 0 { reach * (0.6 + 0.35 * wob) } else { reach * (0.3 + 0.25 * wob) };
                        let Some((tip, cells)) = self.siphon_column(a, rr, r.dir, off, reach, depth, slope) else { continue };
                        any = true;
                        if k == 0 {
                            r.mark = tip;
                        } else {
                            r.goal = tip;
                        }
                        if k >= working || room_t_left <= 0.0 {
                            continue;
                        }
                        let n = ((rate * pace).floor() as usize).min(cells.len());
                        drunk += self.siphon_drink(r, a, &cells[..n], &mut room_t_left, false);
                    }
                    if !any {
                        // The sea in reach is gone: look again (it walks on
                        // to more, or turns to the air).
                        self.rig_set(r, 1);
                        r.b = 0.0;
                        return;
                    }
                } else {
                    // The air: the tip raised, its grille open.
                    let up = unit_of(r.pos);
                    let along = (-up.1 * r.dir, up.0 * r.dir);
                    let root = (r.pos.0 + along.0 * SIPHON_FRONT_M + up.0 * SIPHON_ROOT_H, r.pos.1 + along.1 * SIPHON_FRONT_M + up.1 * SIPHON_ROOT_H);
                    r.mark = (root.0 + along.0 * reach * 0.5 + up.0 * reach * 0.6, root.1 + along.1 * reach * 0.5 + up.1 * reach * 0.6);
                    r.goal = (root.0 + along.0 * reach * 0.2 + up.0 * reach * 0.8, root.1 + along.1 * reach * 0.2 + up.1 * reach * 0.8);
                    let t = (air_kg * pace * working as f64 / 1000.0).min(room_t_left.max(0.0)).min(self.siphon_air_left() / 1000.0);
                    if self.siphon_air_left() <= 0.0 {
                        // The body's air is gone: nothing left here for it.
                        r.done = true;
                    }
                    if t > 0.0 {
                        self.units.air_taken_kg += t * 1000.0;
                        siphon_hold(&mut r.pts, -1.0, t);
                        r.worked_kg += t * 1000.0;
                        drunk += t;
                        room_t_left -= t;
                        r.d = 0xB4C8DC as f64;
                    }
                }
                if oc && pace > 1.2 {
                    self.siphon_lung(r, pace);
                }
                r.b = drunk;
                let _ = room_t;
                r.a = (self.siphon_held_t(r) / tank_t.max(1.0)).clamp(0.0, 1.0);
                if unloading {
                    // Its couriers carry the load up: a share a second, the
                    // last of it as the time runs out.
                    let left = (unload_s - self.rig_in(r)).max(1.0);
                    let share = (1.0 / left).min(1.0);
                    if self.rig_in(r) + 1.0 >= unload_s {
                        // (The last of it; if the climb can't be paid it waits a second more.)
                        if self.siphon_deliver(r, 1.0, true) {
                            self.rig_set(r, 3);
                        }
                    } else {
                        self.siphon_deliver(r, share, true);
                    }
                } else if room_t_left <= 0.0 {
                    self.rig_set(r, 4);
                }
                if std::env::var_os("DFT_RIGDBG").is_some() {
                    let held: f64 = r.pts.iter().filter(|p| p.0 > -1.5).map(|p| p.1).sum();
                    eprintln!("  siphon {} drunk {:.1} fill {:.2} held {:.1} tip {:.1},{:.1} delivered {:.0} kg", if r.c < 0.5 { "liquid" } else { "air" }, drunk, r.a, held, r.mark.0, r.mark.1, r.thrown_kg);
                }
            }
            _ => self.rig_set(r, 1),
        }
        if r.done {
            // Back up with whatever it holds: carried home.
            self.siphon_deliver(r, 1.0, false);
        }
    }

    /// These cells drunk into the abdomen (mined, booked as a cutter's are), once the pump at
    /// the tip has lifted them to the root: paid, or none are drunk and it waits. How many.
    ///
    /// A buried cell drained (`buried`) is left a natural void, as a cave is, unless it touches
    /// the open space: made open, its rock round it would be dig face hundreds of metres under
    /// the flocks (counted as their work, and every drained cell a breach).
    fn siphon_drink(&mut self, r: &mut Rig, a: f64, cells: &[(i64, i64)], room_t_left: &mut f64, buried: bool) -> f64 {
        let root_r = self.ground_at(a, true) + SIPHON_ROOT_H;
        let lift: f64 = cells
            .iter()
            .map(|&c| {
                let m = self.world.material(c.0, c.1);
                self.rig_lift_cost(self.world.planet.mats.get(m).density, root_r - len(mid(c)))
            })
            .sum();
        if !self.rig_pay(lift) {
            return 0.0;
        }
        let mut drunk = 0.0;
        for &c in cells {
            let Some(m) = self.world.mine_cell(c.0, c.1) else { continue };
            self.progress.remove(&c);
            self.reserved.remove(&c);
            if buried && ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| self.open.contains(&(c.0 + d.0, c.1 + d.1))) {
                // (A void under the rock: the liquid round it flows in; the cutters open it
                // when they reach it, as a cave.)
                self.remove_face(c);
                self.sandbox.wake_opened(&self.world, c);
                self.unsettle_around(c);
            } else {
                self.open_cell(c);
            }
            self.cell_mined(c);
            let mat = self.world.planet.mats.get(m);
            let col = mat.colour;
            r.d = ((col[0] as u32) << 16 | (col[1] as u32) << 8 | col[2] as u32) as f64;
            *room_t_left -= mat.density / 1000.0;
            r.worked_kg += mat.density;
            drunk += 1.0;
            siphon_hold(&mut r.pts, m as f64, 1.0);
        }
        drunk
    }

    /// A buried liquid it drinks: any liquid, molten rock and metal too (the heat sink cools the
    /// pools open at the surface; a magma layer or the liquid outer core under the rock is no
    /// one else's).
    fn siphon_buried(&self, c: (i64, i64)) -> bool {
        let m = self.world.material(c.0, c.1);
        m != VACUUM && self.world.planet.mats.get(m).state == State::Liquid
    }

    /// The bore stylet's tip: the shallowest buried liquid (at least `SIPHON_BURIED_M` under the
    /// ground over it, so never an open pool) within `deep` m under its root, in columns from
    /// under it out past its front to twice its reach. None if nothing is buried in reach.
    fn siphon_deep_find(&self, a: f64, rr: f64, dir: f64, reach: f64, deep: f64) -> Option<(f64, f64)> {
        let root_r = self.ground_at(a, true) + SIPHON_ROOT_H;
        let mut best: Option<(f64, (f64, f64))> = None;
        let mut o = 0.0;
        while o <= SIPHON_FRONT_M + 2.0 * reach {
            let ta = a + dir * o / rr;
            let g = self.ground_at(ta, true);
            let u = (ta.cos(), ta.sin());
            let mut d = SIPHON_BURIED_M;
            while root_r - (g - d) <= deep {
                if best.is_some_and(|b| b.0 >= g - d) {
                    break;
                }
                let p = (u.0 * (g - d), u.1 * (g - d));
                if self.siphon_buried(cell_of(p)) {
                    best = Some((g - d, p));
                    break;
                }
                d += 1.0;
            }
            o += 6.0;
        }
        best.map(|b| b.1)
    }

    /// The nearest flock (its direction) with a body of liquid by it worth drinking (as
    /// `siphon_useful` reckons), if any.
    fn siphon_far_work(&self, a: f64, rr: f64, reach: f64, deep: f64, seek: f64) -> Option<f64> {
        let mut best: Option<(f64, f64)> = None;
        for h in self.live_sites() {
            let p = self.site_pos(h);
            let sa = p.1.atan2(p.0);
            let d = ang_dist(a, sa) * rr;
            if best.is_some_and(|b| b.0 <= d) {
                continue;
            }
            if self.siphon_work_at(sa, reach, deep, seek) {
                best = Some((d, sa));
            }
        }
        best.map(|b| b.1)
    }

    /// Whether there is liquid worth a siphon by direction `a`: a body of it at the surface
    /// within its seek, or (its bore stylet) buried under it.
    fn siphon_work_at(&self, a: f64, reach: f64, deep: f64, seek: f64) -> bool {
        let rr = len(self.rig_ground(a)).max(1.0);
        // (Worth the walk only with a body of it: a few wet cells left by a melt or a vent were
        // gone by the time one landed on the comet, and it went home having drunk nothing.)
        if let Some((shore, toward)) = self.siphon_find(a, rr, seek) {
            let at = shore + toward * (SIPHON_FRONT_M + 0.5 * reach) / rr;
            let g = self.ground_at(at, true) - 4.0;
            if self.siphon_count((at.cos() * g, at.sin() * g), 16, false) >= SIPHON_WORTH_CELLS {
                return true;
            }
        }
        deep > 0.0 && [1.0, -1.0].into_iter().any(|d| self.siphon_deep_find(a, rr, d, reach, deep).is_some_and(|tip| self.siphon_count(tip, 12, true) >= SIPHON_WORTH_CELLS))
    }

    /// Where along the ground within `within` m (nearest first, 40 m steps either way) its stylet
    /// would reach a buried liquid: the place's direction and which way it faces.
    fn siphon_deep_near(&self, a: f64, rr: f64, reach: f64, deep: f64, within: f64) -> Option<(f64, f64)> {
        let mut k = 40.0;
        while k <= within {
            for s in [1.0, -1.0] {
                let na = a + s * k / rr;
                let nr = len(self.rig_ground(na)).max(1.0);
                for d in [s, -s] {
                    if self.siphon_deep_find(na, nr, d, reach, deep).is_some() {
                        return Some((na, d));
                    }
                }
            }
            k += 40.0;
        }
        None
    }

    /// The buried pocket's cells round the stylet's tip within 12 m, nearest first (it drains
    /// a hollow outward from the tip), at most 64.
    fn siphon_pocket(&self, tip: (f64, f64)) -> Vec<(i64, i64)> {
        let c0 = cell_of(tip);
        let mut v: Vec<(i64, (i64, i64))> = Vec::new();
        for dx in -12i64..=12 {
            for dy in -12i64..=12 {
                let d2 = dx * dx + dy * dy;
                if d2 > 144 {
                    continue;
                }
                let c = (c0.0 + dx, c0.1 + dy);
                if self.siphon_buried(c) {
                    v.push((d2, c));
                }
            }
        }
        v.sort();
        v.truncate(64);
        v.into_iter().map(|x| x.1).collect()
    }

    /// The body's air not yet drawn off (kg): its whole air about 4 pi R^2 rho0 H (H the
    /// atmosphere's height, rho0 `siphon_air_rho` kg/m3 at the ground), less what siphons took.
    fn siphon_air_left(&self) -> f64 {
        let h = self.world.planet.spec.atmosphere_m.max(0.0);
        let rho = self.world.tune.get("siphon_air_rho", 1.2);
        let rad = self.world.planet.radius;
        (4.0 * std::f64::consts::PI * rad * rad * rho * h - self.units.air_taken_kg).max(0.0)
    }

    /// The nearest cool liquid at the surface within `seek` m along the
    /// ground either way: the shore's direction (the last dry ground before
    /// it) and which way the liquid lies (+1 anticlockwise).
    fn siphon_find(&self, a: f64, rr: f64, seek: f64) -> Option<(f64, f64)> {
        let wet = |s: &Sim, na: f64| {
            let g = s.ground_at(na, true);
            let c = cell_of((na.cos() * (g - 0.5), na.sin() * (g - 0.5)));
            s.siphon_drinkable(c)
        };
        let mut k = 0.0;
        while k <= seek {
            for s in [1.0, -1.0] {
                let na = a + s * k / rr;
                if wet(self, na) {
                    // Back toward where it stands, to the last dry ground.
                    let mut j = k;
                    while j > 0.0 && wet(self, a + s * j / rr) {
                        j -= 2.0;
                    }
                    return Some((a + s * j / rr, s));
                }
            }
            k += 4.0;
        }
        None
    }

    /// A cool liquid it drinks: liquid, freezing below 500 K (molten rock
    /// and metal are the heat sink's).
    fn siphon_drinkable(&self, c: (i64, i64)) -> bool {
        let m = self.world.material(c.0, c.1);
        if m == VACUUM {
            return false;
        }
        let mat = self.world.planet.mats.get(m);
        mat.state == State::Liquid && mat.freezes_at_k.unwrap_or(0.0) < 500.0
    }

    /// The proboscis's tip `off` m out past its front (or the nearest liquid
    /// nearer in), over the liquid, and the liquid cells round it within
    /// `depth` m of the root in the order it drinks them: those standing
    /// highest over a cone of `slope` whose point is under the tip first (the
    /// drawdown: the sea sinks in a dimple that widens as it drinks). The tip
    /// dips to the dimple's bottom.
    #[allow(clippy::too_many_arguments)]
    fn siphon_column(&self, a: f64, rr: f64, dir: f64, off: f64, reach: f64, depth: f64, slope: f64) -> Option<((f64, f64), Vec<(i64, i64)>)> {
        let root_r = self.ground_at(a, true) + SIPHON_ROOT_H;
        let mut tries: Vec<f64> = vec![off];
        let mut o = 4.0;
        while o <= reach {
            tries.push(o);
            o += 3.0;
        }
        for o in tries {
            let ta = a + dir * (SIPHON_FRONT_M + o) / rr;
            let g = self.ground_at(ta, true);
            if root_r - g > depth {
                continue;
            }
            let u = (ta.cos(), ta.sin());
            let half = 16i64;
            let mut cells: Vec<(f64, (i64, i64))> = Vec::new();
            for j in -half..=half {
                let ja = ta + j as f64 / rr;
                let gj = self.ground_at(ja, true);
                let uj = (ja.cos(), ja.sin());
                for k in 0..14 {
                    let rad = gj - 0.5 - k as f64;
                    if root_r - rad > depth {
                        break;
                    }
                    let c = cell_of((uj.0 * rad, uj.1 * rad));
                    if self.siphon_drinkable(c) {
                        cells.push((rad - slope * (j as f64).abs(), c));
                    } else if k > 0 {
                        break;
                    }
                }
            }
            if !cells.is_empty() {
                cells.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
                cells.dedup_by(|x, y| x.1 == y.1);
                cells.truncate(64);
                // (The tip over the dimple's deepest point, dipping to it.)
                let bottom = cells.iter().filter(|x| {
                    let p = mid(x.1);
                    ang_dist(p.1.atan2(p.0), ta) * rr < 1.5
                }).map(|x| len(mid(x.1))).fold(g, f64::min);
                let tip = (u.0 * (bottom.min(g) + 0.5), u.1 * (bottom.min(g) + 0.5));
                return Some((tip, cells.into_iter().map(|x| x.1).collect()));
            }
        }
        None
    }

    /// LUNG, on a surge: the gills breathe the air in (credited, as the
    /// siphon's air), and the wind tears up loose ground round it and flings
    /// it, and the cutters near it.
    fn siphon_lung(&mut self, r: &mut Rig, pace: f64) {
        // (Off the body's finite air, as the grille's is.)
        let kg = (self.world.tune.get("siphon_lung_kg_s", 20000.0) * pace).min(self.siphon_air_left());
        self.units.air_taken_kg += kg;
        self.siphon_credit_air(kg);
        r.thrown_kg += kg;
        let a = r.pos.1.atan2(r.pos.0);
        let rr = len(r.pos).max(1.0);
        let wind = self.world.tune.get("siphon_lung_m", 45.0);
        // Three or four clumps of the loosest ground near it, flung up and
        // over it (the wind's own throw, landing past it as rubble).
        let n = 3 + (rig_hash(r.seed, self.tick as i64, 31) % 2) as i64;
        for i in 0..n {
            let h = rig_hash(r.seed, self.tick as i64, 40 + i);
            let side = if h & 1 == 0 { 1.0 } else { -1.0 };
            let dist = 12.0 + (wind - 12.0) * crate::noise::unit(h ^ 0x51);
            let ga = a + side * dist / rr;
            let g = self.ground_at(ga, true);
            let (u, s) = ((ga.cos(), ga.sin()), (-ga.sin(), ga.cos()));
            let mut clump = Vec::new();
            for k in 0..3 {
                for w in [0.0, 1.0, -1.0] {
                    let c = cell_of((u.0 * (g - 0.5 - k as f64) + s.0 * w, u.1 * (g - 0.5 - k as f64) + s.1 * w));
                    let hard = self.rig_hardness(c);
                    if hard > 0 && (hard <= 6 || self.loose.contains(&c)) {
                        clump.push(c);
                    }
                }
            }
            if clump.is_empty() {
                continue;
            }
            // In toward the gills and up, past it.
            let v = 14.0 + 8.0 * crate::noise::unit(h ^ 0x52);
            let vel = (-s.0 * side * v * 0.8 + u.0 * v * 0.9, -s.1 * side * v * 0.8 + u.1 * v * 0.9);
            let from = (u.0 * (g + 1.0), u.1 * (g + 1.0));
            let kgt = self.rig_throw(&clump, from, vel);
            r.worked_kg += kgt;
        }
        let hurt = self.rig_harm(r.pos, wind, 5);
        r.harmed += hurt;
        if hurt > 0 {
            // (For the screen: how many it flung, and when.)
            r.pts.retain(|p| p.0 != -3.0 && p.0 != -4.0);
            r.pts.push((-3.0, hurt as f64));
            r.pts.push((-4.0, self.time()));
        }
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  siphon lung {:.0} kg of air, {} cutters flung", kg, hurt);
        }
    }

    /// Air arriving at the mother swarm (kg): the body's oxygen share and
    /// nitrogen, or carbon dioxide with no oxygen.
    fn siphon_credit_air(&mut self, kg: f64) {
        let ox = self.world.planet.spec.oxygen.clamp(0.0, 1.0);
        let mut comp = std::collections::BTreeMap::new();
        if ox > 0.0 {
            comp.insert("O".to_string(), ox);
            comp.insert("N".to_string(), 1.0 - ox);
        } else {
            comp.insert("C".to_string(), 0.27);
            comp.insert("O".to_string(), 0.73);
        }
        self.stock.add_composition(&self.world.planet.mats.elements, &comp, kg);
        self.mass += kg;
        self.delivered_credited += kg;
    }

    /// What the abdomen holds (t).
    fn siphon_held_t(&self, r: &Rig) -> f64 {
        r.pts.iter().filter(|p| p.0 > -1.5).map(|&(m, n)| if m < 0.0 { n } else { n * self.world.planet.mats.get(m as MatId).density / 1000.0 }).sum()
    }

    /// A share of what the abdomen holds carried up and credited; with `pay`, only if the climb to
    /// the mother swarm is paid (g times height: rigs.rs `rig_lift_cost`). Whether it went.
    fn siphon_deliver(&mut self, r: &mut Rig, share: f64, pay: bool) -> bool {
        if pay {
            let kg: f64 = r.pts.iter().filter(|p| p.0 > -1.5).map(|&(m, n)| if m < 0.0 { n * 1000.0 } else { n * self.world.planet.mats.get(m as MatId).density }).sum::<f64>() * share.min(1.0);
            let h = len(self.mother_over(r.pos.1.atan2(r.pos.0))) - len(r.pos);
            if !self.rig_pay(self.rig_lift_cost(kg, h)) {
                return false;
            }
        }
        let mut keep = Vec::new();
        for &(m, n) in &r.pts {
            if m < -1.5 {
                keep.push((m, n));
                continue;
            }
            let give = if share >= 1.0 { n } else { n * share };
            if m < 0.0 {
                self.siphon_credit_air(give * 1000.0);
                r.thrown_kg += give * 1000.0;
            } else {
                self.credit(m as MatId, give);
                r.thrown_kg += give * self.world.planet.mats.get(m as MatId).density;
            }
            if n - give > 1e-9 {
                keep.push((m, n - give));
            }
        }
        r.pts = keep;
        true
    }
}

/// `n` more of material `m` (-1 the air, in t) in the abdomen.
fn siphon_hold(pts: &mut Vec<(f64, f64)>, m: f64, n: f64) {
    if let Some(p) = pts.iter_mut().find(|p| p.0 == m) {
        p.1 += n;
    } else {
        pts.push((m, n));
    }
}
