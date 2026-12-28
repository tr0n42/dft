//! The units Benjamin approved on 28 Dec (docs/design/unit-roster.md): the
//! tiller, fracker, express couriers, dowser, tender, siphon, helios flock and
//! maw, each in three tiers (Normal, Elite, Overclocked: Benjamin, 28 Dec:
//! "the verbage for higher tier units will be Normal, Elite, and Overclocked.
//! OC Units behave erratically as you outlined."), and the lottery's
//! necromancer, phage, shepherd and the Eater of Worlds.
//!
//! One platform for all of them ("rigs"): each is a `Rig` stepped once a game
//! second by its own file (units/rig_<kind>.rs), drawn by the game from a
//! `RigView` (game/src/rigs.rs). They come down from the mother swarm (nothing
//! from nowhere) and go back into it.
//!
//! Overclocked rigs share the Accelerator's erratic pace (`rig_pace`): surges
//! of about twice their speed for 1-2 s at seeded gaps of 4-15 s, then a
//! second's stall (docs/art-direction/2026-12-28-unit-set/direction.md,
//! Overclocked 5), and the takeover the first time one appears (6).

use super::*;
use crate::world::Look;

/// What kind of rig.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RigKind {
    Tiller,
    Fracker,
    Express,
    Dowser,
    Tender,
    Siphon,
    Helios,
    Maw,
    Necromancer,
    Phage,
    Shepherd,
    Eater,
}

impl RigKind {
    pub const ALL: [RigKind; 12] = [
        RigKind::Tiller,
        RigKind::Fracker,
        RigKind::Express,
        RigKind::Dowser,
        RigKind::Tender,
        RigKind::Siphon,
        RigKind::Helios,
        RigKind::Maw,
        RigKind::Necromancer,
        RigKind::Phage,
        RigKind::Shepherd,
        RigKind::Eater,
    ];

    pub fn name(self) -> &'static str {
        match self {
            RigKind::Tiller => "tiller",
            RigKind::Fracker => "fracker",
            RigKind::Express => "express",
            RigKind::Dowser => "dowser",
            RigKind::Tender => "tender",
            RigKind::Siphon => "siphon",
            RigKind::Helios => "helios",
            RigKind::Maw => "maw",
            RigKind::Necromancer => "necromancer",
            RigKind::Phage => "phage",
            RigKind::Shepherd => "shepherd",
            RigKind::Eater => "eater",
        }
    }

    /// The name on screen.
    pub fn title(self) -> &'static str {
        match self {
            RigKind::Tiller => "TILLER",
            RigKind::Fracker => "FRACKER",
            RigKind::Express => "EXPRESS COURIERS",
            RigKind::Dowser => "DOWSER",
            RigKind::Tender => "TENDER",
            RigKind::Siphon => "SIPHON",
            RigKind::Helios => "HELIOS FLOCK",
            RigKind::Maw => "MAW",
            RigKind::Necromancer => "NECROMANCER",
            RigKind::Phage => "PHAGE",
            RigKind::Shepherd => "SHEPHERD",
            RigKind::Eater => "THE EATER OF WORLDS",
        }
    }

    pub fn parse(s: &str) -> Option<RigKind> {
        let s = s.trim().to_ascii_lowercase();
        RigKind::ALL.into_iter().find(|k| k.name() == s || (s.len() >= 3 && k.name().starts_with(&s)))
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// Whether it comes in tiers (the lottery's own units don't).
    pub fn tiered(self) -> bool {
        !matches!(self, RigKind::Necromancer | RigKind::Phage | RigKind::Shepherd | RigKind::Eater)
    }
}

/// A unit's tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub enum Tier {
    #[default]
    Normal,
    Elite,
    Overclocked,
}

impl Tier {
    pub const ALL: [Tier; 3] = [Tier::Normal, Tier::Elite, Tier::Overclocked];

    pub fn name(self) -> &'static str {
        match self {
            Tier::Normal => "normal",
            Tier::Elite => "elite",
            Tier::Overclocked => "oc",
        }
    }

    pub fn parse(s: &str) -> Option<Tier> {
        match s.trim().to_ascii_lowercase().as_str() {
            "normal" | "n" | "0" | "" => Some(Tier::Normal),
            "elite" | "e" | "1" => Some(Tier::Elite),
            "oc" | "overclocked" | "o" | "2" => Some(Tier::Overclocked),
            _ => None,
        }
    }

    pub fn index(self) -> u8 {
        self as u8
    }
}

/// One rig. Its own file reads the fields as it likes (`state` its own
/// numbering, `a`-`d` its own numbers, `pts` its own points); the platform
/// moves it from `prev` to `pos` on screen over the second after `moved_at`.
#[derive(Debug, Clone, Default)]
pub struct Rig {
    pub kind: Option<RigKind>,
    pub tier: Tier,
    pub id: u32,
    pub pos: (f64, f64),
    pub prev: (f64, f64),
    pub moved_at: u64,
    pub state: u8,
    /// The tick its state began.
    pub since: u64,
    /// The direction round the body it works in (+1 or -1).
    pub dir: f64,
    pub goal: (f64, f64),
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    /// Points of its own (tentacle tips, couriers, kites, marks...).
    pub pts: Vec<(f64, f64)>,
    /// Where it works on now (claws, blade, laser...).
    pub mark: (f64, f64),
    pub seed: u64,
    /// Overclocked: surging until, stalled until, the next surge (ticks),
    /// and when the takeover began (0: not yet).
    pub surge_until: u64,
    pub stall_until: u64,
    pub next_surge: u64,
    pub took_at: u64,
    /// What it has done: kg loosened, thrown, moved, cells charted...
    pub worked_kg: f64,
    pub thrown_kg: f64,
    pub harmed: u32,
    /// Done: it goes back up into the mother swarm and away.
    pub done: bool,
}

impl Rig {
    pub fn kind(&self) -> RigKind {
        self.kind.unwrap_or(RigKind::Tiller)
    }
}

/// A rig as the screen needs it (see `Rig`).
#[derive(Debug, Clone)]
pub struct RigView {
    pub kind: RigKind,
    pub tier: Tier,
    pub id: u32,
    pub state: u8,
    pub from: (f64, f64),
    pub to: (f64, f64),
    pub t0: f64,
    pub t1: f64,
    /// When its state began (game s).
    pub since: f64,
    pub dir: f32,
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub mark: (f64, f64),
    pub goal: (f64, f64),
    pub pts: Vec<(f64, f64)>,
    /// Overclocked: 1 surging, 2 stalled, 0 neither; when its takeover began
    /// (game s; -1e9 none).
    pub mood: u8,
    pub took_at: f64,
    pub seed: u64,
    /// The mother swarm over it (where it came from, and where couriers go).
    pub mother: (f64, f64),
}

impl RigView {
    pub fn at(&self, t: f64) -> (f64, f64) {
        let k = if self.t1 > self.t0 { ((t - self.t0) / (self.t1 - self.t0)).clamp(0.0, 1.0) } else { 1.0 };
        (self.from.0 + (self.to.0 - self.from.0) * k, self.from.1 + (self.to.1 - self.from.1) * k)
    }
}

/// How long an overclocked rig's takeover takes before it works (s).
pub const TAKEOVER_S: f64 = 4.0;
/// States every rig shares: 0 coming down from the mother swarm, 250 the
/// takeover (Overclocked, first appearance), 251 going back up. Its own file
/// numbers the rest from 1.
pub const RIG_DESCEND: u8 = 0;
pub const RIG_TAKEOVER: u8 = 250;
pub const RIG_LEAVE: u8 = 251;

impl Sim {
    /// A rig of kind `k` in tier `t` made at once and free (to watch, as
    /// `summon`), coming down from the mother swarm over `over` if given,
    /// else over the busiest flock. Its id, or why there is none.
    pub fn spawn_rig(&mut self, k: RigKind, t: Tier, over: Option<(f64, f64)>) -> Result<u32, String> {
        let t = if k.tiered() { t } else { Tier::Normal };
        let at = match over {
            Some(p) => p,
            None => self.rig_site(k).ok_or_else(|| "no flock is working yet".to_string())?,
        };
        let a = at.1.atan2(at.0);
        let id = self.units.next_id;
        self.units.next_id += 1;
        let start = self.mother_over(a);
        let seed = rig_hash(id as u64, self.tick as i64, k as i64);
        let r = Rig {
            kind: Some(k),
            tier: t,
            id,
            pos: start,
            prev: start,
            moved_at: self.tick,
            state: RIG_DESCEND,
            since: self.tick,
            dir: if seed & 1 == 0 { 1.0 } else { -1.0 },
            goal: at,
            seed,
            next_surge: self.tick + self.ticks(6.0 + 6.0 * crate::noise::unit(seed ^ 0x5E)),
            ..Default::default()
        };
        self.units.rigs.push(r);
        self.director_log_push(format!("a {} ({}) comes down from the mother swarm", k.title().to_lowercase(), t.name()));
        Ok(id)
    }

    /// Where a rig of kind `k` is sent with no place given: over the flock
    /// with the most cutters working (the first live one if none counted).
    fn rig_site(&self, _k: RigKind) -> Option<(f64, f64)> {
        let live = self.live_sites();
        let best = live.iter().copied().max_by_key(|&h| (self.slot_flocks.get(h).map_or(0, |f| f.n), std::cmp::Reverse(h)))?;
        Some(self.site_pos(best))
    }

    /// Every tick: step the rigs whose tick of the second this is (each rig once a game second,
    /// on its own phase: the second's batch was already the dearest tick; the performance critic,
    /// 28 Dec). Each kind's time goes to `rig_prof`.
    pub(super) fn rigs_work(&mut self) {
        if self.units.rigs.is_empty() {
            return;
        }
        let sec = self.ticks(1.0).max(1);
        let mut rigs = std::mem::take(&mut self.units.rigs);
        for r in rigs.iter_mut() {
            if (self.tick + r.id as u64 * 7) % sec != 0 {
                continue;
            }
            let q = clock();
            let kind_i = r.kind().index();
            // (TAMING's lever: the Overclocked harm's reach and count, a factor a kind; the
            // game-flow critic, 28 Dec.)
            self.units.hazard_now = self.world.tune.get(&format!("{}_oc_hazard", r.kind().name()), 1.0).max(0.0);
            r.prev = r.pos;
            r.moved_at = self.tick;
            match r.state {
                RIG_DESCEND => self.rig_descend(r),
                RIG_TAKEOVER => {
                    if self.tick >= r.since + self.ticks(TAKEOVER_S) {
                        self.rig_set(r, 1);
                    }
                }
                RIG_LEAVE => {
                    let up = self.mother_over(r.pos.1.atan2(r.pos.0));
                    if approach(&mut r.pos, up, 40.0) {
                        r.kind = None;
                    }
                }
                _ => match r.kind() {
                    RigKind::Tiller => self.tiller_step(r),
                    RigKind::Fracker => self.fracker_step(r),
                    RigKind::Express => self.express_step(r),
                    RigKind::Dowser => self.dowser_step(r),
                    RigKind::Tender => self.tender_step(r),
                    RigKind::Siphon => self.siphon_step(r),
                    RigKind::Helios => self.helios_step(r),
                    RigKind::Maw => self.maw_step(r),
                    RigKind::Necromancer => self.necromancer_step(r),
                    RigKind::Phage => self.phage_step(r),
                    RigKind::Shepherd => self.shepherd_step(r),
                    RigKind::Eater => self.eater_step(r),
                },
            }
            if r.done && r.state != RIG_LEAVE {
                self.rig_set(r, RIG_LEAVE);
            }
            let step = clock() - q;
            self.units.rig_prof[kind_i] += step;
            if std::env::var_os("DFT_RIGDBG").is_some() {
                // (The step's own sim time and the kind's total so far: each unit's cost line, the
                // performance critic, 28 Dec.)
                let rr = len(r.pos);
                eprintln!("rig {} {} t{:.0} state {} a {:.5} r {:.1} ground {:.1} b {:.0} c {:.0} worked {:.0} kg thrown {:.0} harmed {} step_ms {:.3} kind_ms {:.1}", r.kind().name(), r.tier.name(), self.tick as f64 * self.eco.tick_s, r.state, r.pos.1.atan2(r.pos.0), rr, self.ground_at(r.pos.1.atan2(r.pos.0), true), r.b, r.c, r.worked_kg, r.thrown_kg, r.harmed, step * 1000.0, self.units.rig_prof[kind_i] * 1000.0);
            }
        }
        rigs.retain(|r| r.kind.is_some());
        // (Any made while they stepped, kept after them.)
        rigs.append(&mut self.units.rigs);
        self.units.rigs = rigs;
    }

    /// Down from the mother swarm to its place on the ground; then the
    /// takeover (Overclocked) or its work.
    fn rig_descend(&mut self, r: &mut Rig) {
        let a = r.goal.1.atan2(r.goal.0);
        let ground = self.ground_at(a, true);
        let land = (a.cos() * ground, a.sin() * ground);
        if approach(&mut r.pos, land, 45.0) {
            if r.tier == Tier::Overclocked && r.took_at == 0 {
                r.took_at = self.tick;
                self.rig_set(r, RIG_TAKEOVER);
            } else {
                self.rig_set(r, 1);
            }
        }
    }

    pub(super) fn rig_set(&self, r: &mut Rig, state: u8) {
        r.state = state;
        r.since = self.tick;
    }

    /// Seconds in its state.
    pub(super) fn rig_in(&self, r: &Rig) -> f64 {
        (self.tick - r.since) as f64 * self.eco.tick_s
    }

    /// How fast it works this second, against its Normal pace: 1 Normal,
    /// a little more Elite; Overclocked surges (2x), stalls (0) and runs
    /// at 1 between (seeded, never periodic).
    pub(super) fn rig_pace(&self, r: &mut Rig) -> f64 {
        match r.tier {
            Tier::Normal => 1.0,
            Tier::Elite => 1.25,
            Tier::Overclocked => {
                let now = self.tick;
                if now < r.surge_until {
                    return 2.0 + 0.5 * crate::noise::unit(rig_hash(r.seed, now as i64, 1));
                }
                if now < r.stall_until {
                    return 0.0;
                }
                if now >= r.next_surge {
                    let h = rig_hash(r.seed, now as i64, 2);
                    let dur = 1.0 + (h % 2) as f64;
                    r.surge_until = now + self.ticks(dur);
                    r.stall_until = r.surge_until + self.ticks(1.0);
                    r.next_surge = r.stall_until + self.ticks(4.0 + 11.0 * crate::noise::unit(h ^ 0x9A));
                    return 2.0;
                }
                1.0
            }
        }
    }

    /// The ground's surface point in direction `a`.
    pub(super) fn rig_ground(&self, a: f64) -> (f64, f64) {
        let g = self.ground_at(a, true);
        (a.cos() * g, a.sin() * g)
    }

    /// A cell's hardness (0 for open cells and liquids).
    pub(super) fn rig_hardness(&self, c: (i64, i64)) -> u8 {
        let m = self.world.material(c.0, c.1);
        if m == VACUUM {
            return 0;
        }
        let mat = self.world.planet.mats.get(m);
        if mat.state == State::Liquid {
            return 0;
        }
        mat.hardness
    }

    /// Cell `c` crunched loose where it lies (it stays, booked, as rubble
    /// the cutters take at once).
    pub(super) fn rig_loosen(&mut self, c: (i64, i64)) -> bool {
        let m = self.world.material(c.0, c.1);
        if m == VACUUM || self.loose.contains(&c) || self.world.planet.mats.get(m).state == State::Liquid {
            return false;
        }
        self.loose.insert(c);
        self.world.set_look(c.0, c.1, Look::RUBBLE);
        if self.could_settle(c) {
            self.settling.insert(c);
        }
        true
    }

    /// Cells lifted out of the ground and thrown from `from` at `vel` as one
    /// clump (they land as loose rubble, booked cell by cell; ground kicked up
    /// falls back as on a bigger world, `Flight::fall`). The kg thrown.
    pub(super) fn rig_throw(&mut self, cells: &[(i64, i64)], from: (f64, f64), vel: (f64, f64)) -> f64 {
        let mut mats = Vec::new();
        let mut kg = 0.0;
        for &q in cells {
            if mats.len() >= 8 {
                break;
            }
            let Some(m) = self.world.lift_cell(q.0, q.1) else { continue };
            self.undope(q, false);
            self.progress.remove(&q);
            self.reserved.remove(&q);
            self.loose.remove(&q);
            self.open_cell(q);
            self.cell_mined(q);
            kg += self.world.planet.mats.get(m).density;
            mats.push(m);
        }
        if mats.is_empty() {
            return 0.0;
        }
        let mut out = Vec::new();
        // (A pull of its own on top of the body's, on the lever: 9.8 m/s2 today, none at the real
        // end; the accuracy critic, 28 Dec.)
        let fall = 9.8 * crate::spectacle::factor(|k, d| self.world.tune.get(k, d), crate::spectacle::Part::RigFall);
        let how = crate::bodies::Flight { fall, ..Default::default() };
        let (mut from, mut vel) = (from, vel);
        if !self.bodies.shown(cell_of(from)) {
            // Out of sight it is set down at once: where its arc would end, not under where it
            // left (the ground mustn't differ with where the camera was; the accuracy critic).
            let r = len(from).max(1.0);
            let up = (from.0 / r, from.1 / r);
            let side = (-up.1, up.0);
            let g = (self.world.planet.real_surface_gravity() + fall).max(1e-3);
            let vu = vel.0 * up.0 + vel.1 * up.1;
            let vs = vel.0 * side.0 + vel.1 * side.1;
            let t = (2.0 * vu.max(0.0) / g).min(600.0);
            let a = from.1.atan2(from.0) + vs * t / r;
            let g0 = self.rig_ground(a);
            let gr = len(g0).max(1.0);
            from = (g0.0 + g0.0 / gr * 1.5, g0.1 + g0.1 / gr * 1.5);
            vel = (0.0, 0.0);
        }
        self.bodies.throw_flight(&mut self.world, from, &mats, vel, how, &mut out);
        let mut landed = Vec::new();
        for (t, m) in out {
            self.loose.insert(t);
            self.world.set_look(t.0, t.1, Look::RUBBLE);
            self.settling.insert(t);
            landed.push(Change { cell: t, from: VACUUM, to: m });
        }
        if !landed.is_empty() {
            self.apply_sandbox(landed);
        }
        kg
    }

    /// What breaking these cells costs (E): what a cutter spends cutting them (its upkeep over the
    /// cutting time); loose ground is free. The one price every rig pays for rock it breaks (the
    /// accuracy critic, 28 Dec: each file set its own, and most paid none).
    pub(super) fn rig_break_cost(&self, cells: &[(i64, i64)]) -> f64 {
        let h = &self.eco.harvester;
        let mut e = 0.0;
        for c in cells {
            if self.loose.contains(c) {
                continue;
            }
            let m = self.world.material(c.0, c.1);
            if m == VACUUM {
                continue;
            }
            let mat = self.world.planet.mats.get(m);
            e += h.upkeep * h.dig_s_for(mat.hardness) / h.cargo_kg.max(1.0) * mat.density;
        }
        e
    }

    /// What lifting `kg` by `h_m` metres costs (E: 4 MJ each), at the body's pull.
    #[allow(dead_code)]
    pub(super) fn rig_lift_cost(&self, kg: f64, h_m: f64) -> f64 {
        kg * self.world.planet.real_surface_gravity() * h_m.max(0.0) / 4.0e6
    }

    /// Pays `e` from the swarm's store if it holds it (true), else pays nothing (false: the rig
    /// waits). Every rig's work goes through here.
    pub(super) fn rig_pay(&mut self, e: f64) -> bool {
        if e <= 0.0 {
            return true;
        }
        if self.energy < e {
            return false;
        }
        self.spend_energy(crate::energy::Use::Units, e);
        true
    }

    /// Cutters on trips within `r` of `at` killed (at most `most`): an
    /// overclocked rig's harm. How many.
    pub(super) fn rig_harm(&mut self, at: (f64, f64), r: f64, most: usize) -> u32 {
        // (Scaled by the stepping rig's hazard: TAMING.)
        let k = self.units.hazard_now;
        if k <= 0.0 {
            return 0;
        }
        let near = self.slots_near(at, r * k.sqrt(), ((most as f64) * k).round() as usize);
        let n = near.len() as u32;
        for (h, i, p) in near {
            self.slot_lose(h, i, p);
        }
        n
    }

    /// Every rig, for drawing.
    pub fn rig_views(&self) -> Vec<RigView> {
        let t = |tick: u64| tick as f64 * self.eco.tick_s;
        let sec = self.ticks(1.0) as f64 * self.eco.tick_s;
        self.units
            .rigs
            .iter()
            .filter_map(|r| {
                let k = r.kind?;
                let mood = if r.tier != Tier::Overclocked {
                    0
                } else if self.tick < r.surge_until {
                    1
                } else if self.tick < r.stall_until {
                    2
                } else {
                    0
                };
                Some(RigView {
                    kind: k,
                    tier: r.tier,
                    id: r.id,
                    state: r.state,
                    from: r.prev,
                    to: r.pos,
                    t0: t(r.moved_at),
                    t1: t(r.moved_at) + sec,
                    since: t(r.since),
                    dir: r.dir as f32,
                    a: r.a as f32,
                    b: r.b as f32,
                    c: r.c as f32,
                    d: r.d as f32,
                    mark: r.mark,
                    goal: r.goal,
                    pts: r.pts.clone(),
                    mood,
                    took_at: if r.took_at > 0 { t(r.took_at) } else { -1e9 },
                    seed: r.seed,
                    mother: self.mother_over(r.pos.1.atan2(r.pos.0)),
                })
            })
            .collect()
    }

    /// The rigs' part of the state hash.
    pub(super) fn rigs_hash(&self) -> u64 {
        let mut h = 0x51C5u64;
        for r in &self.units.rigs {
            h = rig_hash(h ^ r.id as u64, (r.pos.0 * 16.0) as i64, (r.pos.1 * 16.0) as i64 ^ r.state as i64);
            // (Its tier, numbers, timers and points too: a divergence there shows before it moves
            // the rig.)
            h = rig_hash(h ^ r.tier.index() as u64, r.a.to_bits() as i64 ^ r.b.to_bits() as i64, r.c.to_bits() as i64 ^ r.d.to_bits() as i64);
            h = rig_hash(h ^ r.surge_until ^ r.stall_until.rotate_left(17), r.next_surge as i64, r.pts.len() as i64 ^ r.worked_kg.to_bits() as i64);
            for p in &r.pts {
                h = rig_hash(h, p.0.to_bits() as i64, p.1.to_bits() as i64);
            }
        }
        h
    }
}

/// A hash of a few numbers (the sim's own, so replays hold).
pub(super) fn rig_hash(a: u64, b: i64, c: i64) -> u64 {
    crate::noise::hash(a, b, c, 0x8167)
}
