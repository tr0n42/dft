//! Normal, Elite and Overclocked for the units built before 28 Dec (Benjamin,
//! 28 Dec: "the verbage for higher tier units will be Normal, Elite, and
//! Overclocked. OC Units behave erratically as you outlined."). The new units
//! carry their tier on each rig (units/rigs.rs); these carry one tier a kind,
//! set by the recorded input `Input::HullTier` (the meta tree's elite, the
//! Accelerator's overclock).
//!
//! Elite fixes a weakness and works better (numbers on the economy, applied on
//! a change of tier, old factor out and new in). Overclocked is a new trick
//! with visible harm near it, never to the core (docs/design/unit-roster.md,
//! "Overclocks for the units already planned"), worked once a game second in
//! `tier_tricks`:
//!
//! - cutter GORGER: carries 3x; now and then a gorged one bursts, its load
//!   scattered as rubble.
//! - hauler BLOAT: overfills (2x) and drips rubble from the hold on the way up,
//!   onto the cutters under it.
//! - sapper CHAIN: a charge sets off buried neighbours (two small blasts each
//!   side after it).
//! - Accumulator GLUTTON: feeds from the ground under its feet (energy, booked
//!   from the cells' mass), leaving glass; the cutters there die in the heat.
//! - tunneler HYDRA: the shaft splits and every split shakes it down: rings of
//!   rock round its head loosened, cutters near it buried.
//! - heat sink LEECH: magma's heat into energy (up to Carnot), steam bursts
//!   that kill cutters near it.
//! - forester WILDFIRE: its burns come three times as often; the fire jumps to
//!   the couriers and cutters near it.
//! - abductor THRALL: each catch rebuilt as a short-lived digging cohort
//!   (cutters added to the nearest flock, from the catch's mass), which wander
//!   into traffic and die within a minute.

use super::*;
use crate::world::Look;

/// The units built before the rigs, that take a tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Hull {
    Cutter,
    Hauler,
    Sapper,
    Accumulator,
    Tunneler,
    HeatSink,
    Forester,
    Abductor,
}

impl Hull {
    pub const ALL: [Hull; 8] = [Hull::Cutter, Hull::Hauler, Hull::Sapper, Hull::Accumulator, Hull::Tunneler, Hull::HeatSink, Hull::Forester, Hull::Abductor];

    pub fn name(self) -> &'static str {
        match self {
            Hull::Cutter => "cutter",
            Hull::Hauler => "hauler",
            Hull::Sapper => "sapper",
            Hull::Accumulator => "accumulator",
            Hull::Tunneler => "tunneler",
            Hull::HeatSink => "heatsink",
            Hull::Forester => "forester",
            Hull::Abductor => "abductor",
        }
    }

    pub fn parse(s: &str) -> Option<Hull> {
        let s = s.trim().to_ascii_lowercase().replace(['-', ' ', '_'], "");
        Hull::ALL.into_iter().find(|h| h.name() == s || (s.len() >= 3 && h.name().starts_with(&s)))
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// Its overclock's name.
    pub fn overclock(self) -> &'static str {
        match self {
            Hull::Cutter => "GORGER",
            Hull::Hauler => "BLOAT",
            Hull::Sapper => "CHAIN",
            Hull::Accumulator => "GLUTTON",
            Hull::Tunneler => "HYDRA",
            Hull::HeatSink => "LEECH",
            Hull::Forester => "WILDFIRE",
            Hull::Abductor => "THRALL",
        }
    }
}

/// A short-lived digging cohort the THRALL made: where, until.
#[derive(Debug, Clone, Copy, Default)]
pub struct Thralls {
    pub at: (f64, f64),
    pub until: u64,
}

impl Sim {
    /// A kind's tier now.
    pub fn hull_tier(&self, h: Hull) -> Tier {
        self.units.tiers[h.index()]
    }

    /// The LEECH's steam bursts lately (game s, where), for the screen.
    pub fn ground_steam(&self) -> Vec<(f64, (f64, f64))> {
        self.units.steam.iter().map(|&(t, p)| (t as f64 * self.eco.tick_s, p)).collect()
    }

    /// Every kind's tier (for the screen).
    pub fn hull_tiers(&self) -> [Tier; 8] {
        self.units.tiers
    }

    /// Sets a kind's tier (the recorded input): Elite's numbers out for the
    /// old tier and in for the new.
    pub fn set_hull_tier(&mut self, h: Hull, t: Tier) {
        let old = self.units.tiers[h.index()];
        if old == t {
            return;
        }
        // (Overclocked is grown from the Elite: it keeps the Elite's fix.)
        let k = |t: Tier, x: f64| if t == Tier::Normal { 1.0 } else { x };
        let r = |x: f64| k(t, x) / k(old, x);
        let u = &mut self.eco.units;
        match h {
            // (The cutters' factors go through `cutter_levers`.)
            Hull::Cutter => {}
            Hull::Hauler => {
                self.eco.hauler.speed *= r(1.3);
                self.eco.hauler.capacity_kg *= r(1.25) * if t == Tier::Overclocked { 2.0 } else { 1.0 } / if old == Tier::Overclocked { 2.0 } else { 1.0 };
            }
            Hull::Sapper => {
                u.sapper.yield_kt *= r(1.5);
            }
            Hull::Accumulator => {
                self.eco.accumulator.walk_mps *= r(1.3);
            }
            Hull::Tunneler => {
                u.tunneler.drill_power *= r(1.5);
            }
            Hull::HeatSink => {
                // (Twice the fins: freezes twice as fast and reaches further.)
                u.heatsink.freeze_per_s = ((u.heatsink.freeze_per_s as f64) * r(2.0)).round().max(1.0) as u32;
                u.heatsink.grow_m_per_s *= r(1.5);
                u.heatsink.life_s *= r(3.0);
            }
            Hull::Forester => {
                u.forester.stride_speed *= r(1.3);
                u.forester.work_speed *= r(1.3);
                u.forester.bag_kg *= r(1.5);
                let b = |t: Tier| if t == Tier::Overclocked { 3.0 } else { 1.0 };
                u.forester.burn_every_s *= b(old) / b(t);
            }
            Hull::Abductor => {
                u.abductor.chase_speed *= r(1.3);
                u.abductor.bag_kg *= r(1.5);
                u.abductor.hp *= r(2.0);
            }
        }
        self.units.tiers[h.index()] = t;
        self.director_log_push(format!("the {} is {} now", h.name(), match t {
            Tier::Normal => "normal".to_string(),
            Tier::Elite => "elite".to_string(),
            Tier::Overclocked => format!("overclocked ({})", h.overclock()),
        }));
    }

    /// The cutters' factors from their tier, on top of the run's levers.
    pub(super) fn cutter_tier_levers(&self, l: &mut crate::economy::CutterLevers) {
        match self.units.tiers[Hull::Cutter.index()] {
            Tier::Normal => {}
            Tier::Elite => {
                l.speed *= 1.3;
                l.cut_speed *= 1.3;
            }
            Tier::Overclocked => {
                l.speed *= 1.3;
                l.cut_speed *= 1.3;
                // GORGER: it digests as it cuts and carries three times as much.
                l.cargo *= 3.0;
            }
        }
    }

    /// Every second: the overclocked kinds' tricks (see the top of the file).
    pub(super) fn tier_tricks(&mut self) {
        if !self.units.tiers.contains(&Tier::Overclocked) && self.units.thralls.is_empty() {
            return;
        }
        let now = self.tick;
        // (Their harm at full: TAMING for the built kinds is still to come.)
        self.units.hazard_now = 1.0;
        let roll = |salt: u64| crate::noise::unit(rig_hash(now, salt as i64, 0x71E5));
        let tiers = self.units.tiers;
        let oc = |h: Hull| tiers[h.index()] == Tier::Overclocked;
        // GORGER: one in a few seconds, a gorged cutter bursts where it flies.
        if oc(Hull::Cutter) && roll(1) < 0.3 {
            if let Some(&h) = self.live_sites().iter().max_by_key(|&&h| (self.slot_flocks.get(h).map_or(0, |f| f.n), std::cmp::Reverse(h))) {
                let at = self.site_pos(h);
                let near = self.slots_near(at, 60.0, 8);
                if !near.is_empty() {
                    let (fh, i, p) = near[(roll(2) * near.len() as f64) as usize % near.len()];
                    self.slot_lose(fh, i, p);
                    self.units.tier_harm[Hull::Cutter.index()] += 1;
                }
            }
        }
        // BLOAT: a lifting hauler drips rubble on the cutters under it.
        if oc(Hull::Hauler) && roll(3) < 0.5 {
            // (Where each is on its way up, near enough: along from its drop-off to the swarm.)
            let lifting: Vec<(f64, f64)> = self.haulers.iter().filter(|h| h.alive && matches!(h.state, HaulerState::Lifting)).map(|h| {
                let k = if h.t1 > h.t0 { ((now.saturating_sub(h.t0)) as f64 / (h.t1 - h.t0) as f64).clamp(0.0, 1.0) } else { 1.0 };
                (h.from.0 + (h.to.0 - h.from.0) * k, h.from.1 + (h.to.1 - h.from.1) * k)
            }).collect();
            if !lifting.is_empty() {
                let p = lifting[(roll(4) * lifting.len() as f64) as usize % lifting.len()];
                let r = len(p).max(1.0);
                self.spill_cargo(p, 400.0, (-p.0 / r * 3.0, -p.1 / r * 3.0), rig_hash(now, 5, 0));
                let g = self.ground_at(p.1.atan2(p.0), true);
                let under = (p.0 / r * g, p.1 / r * g);
                let n = self.rig_harm(under, 10.0, 2);
                self.units.tier_harm[Hull::Hauler.index()] += n;
            }
        }
        // CHAIN: each new sapper blast sets off two buried neighbours.
        if oc(Hull::Sapper) {
            while self.units.chain_seen < self.units.blasts {
                self.units.chain_seen += 1;
                let Some(at) = self.units.last_blast_at else { break };
                let kt = (self.eco.units.sapper.yield_kt * 0.2).max(0.5);
                let a = at.1.atan2(at.0);
                let r = len(at).max(1.0);
                for side in [-1.0, 1.0] {
                    let na = a + side * (40.0 + 30.0 * roll(6 + side as u64)) / r;
                    let g = self.ground_at(na, true);
                    let over = (na.cos() * (g + 5.0), na.sin() * (g + 5.0));
                    self.units.chain_due.push((now + self.ticks(1.0 + roll(8 + side as u64) * 1.5), over, kt));
                }
            }
            let due: Vec<(u64, (f64, f64), f64)> = self.units.chain_due.iter().copied().filter(|d| d.0 <= now).collect();
            self.units.chain_due.retain(|d| d.0 > now);
            for (_, over, kt) in due {
                let depth = self.test_blast_depth(kt);
                self.test_blast_of(over, kt, depth, crate::charge::Charge::Conventional);
                self.units.tier_harm[Hull::Sapper.index()] += 1;
                // (Its own blasts set off nothing more: one link of chain a charge.)
                self.units.chain_seen = self.units.blasts;
            }
        }
        // GLUTTON: an Accumulator feeds from the ground under its feet.
        if oc(Hull::Accumulator) && !self.accumulators.is_empty() {
            let accs: Vec<(f64, [f64; 4], [f64; 4])> = self.accumulators.iter().map(|a| (a.a, a.foot_a, a.foot_r)).collect();
            for (k, (_, fa, fr)) in accs.into_iter().enumerate() {
                let j = (roll(10 + k as u64) * 4.0) as usize % 4;
                let foot = (fa[j].cos() * fr[j], fa[j].sin() * fr[j]);
                let r = len(foot).max(1.0);
                let mut fed = 0.0;
                for d in 1..4 {
                    for s in -1..=1 {
                        let p = (foot.0 - foot.0 / r * d as f64 - foot.1 / r * s as f64, foot.1 - foot.1 / r * d as f64 + foot.0 / r * s as f64);
                        let c = cell_of(p);
                        let m = self.world.material(c.0, c.1);
                        if m == VACUUM || self.world.look(c.0, c.1) == Look::GLASS {
                            continue;
                        }
                        // (Its surface glazed: the cell stays, booked, a glass the cutters cut slowly;
                        // the energy is the heat of what it burned off it, a share of a cell's mass.)
                        self.world.set_look(c.0, c.1, Look::GLASS);
                        fed += self.world.planet.mats.get(m).density * 0.02;
                    }
                }
                if fed > 0.0 {
                    // (2.2 E a kg burned, the furnace's rate for rock.)
                    let e = fed * 2.2;
                    self.energy += e;
                    self.units.glutton_e += e;
                }
                if roll(14 + k as u64) < 0.25 {
                    let n = self.rig_harm(foot, 12.0, 2);
                    self.units.tier_harm[Hull::Accumulator.index()] += n;
                }
            }
        }
        // HYDRA: the tunneler's shaft shakes down round its head.
        if oc(Hull::Tunneler) && roll(20) < 0.25 {
            let heads: Vec<(f64, f64)> = self.units.openers.iter().map(|o| o.head).collect();
            if !heads.is_empty() {
                let head = heads[(roll(21) * heads.len() as f64) as usize % heads.len()];
                for k in 0..24 {
                    let ang = k as f64 / 24.0 * std::f64::consts::TAU;
                    let rr = 6.0 + 2.0 * roll(22 + k);
                    let c = cell_of((head.0 + ang.cos() * rr, head.1 + ang.sin() * rr));
                    self.rig_loosen(c);
                }
                let n = self.rig_harm(head, 25.0, 3);
                self.units.tier_harm[Hull::Tunneler.index()] += n;
            }
        }
        // LEECH: working heat sinks turn the magma's heat into energy; now and
        // then steam bursts out round one.
        if oc(Hull::HeatSink) {
            let working: Vec<(f64, f64)> = self.units.bots.iter().filter(|b| b.state == HeatState::Work).map(|b| b.pos).collect();
            for (k, p) in working.iter().enumerate() {
                // (The heat a second of freezing gives, at Carnot's 79% here.)
                let e = self.eco.units.heatsink.power_per_tonne * self.eco.units.heatsink.freeze_per_s as f64 * 2.0 * 0.79;
                self.energy += e;
                self.units.leech_e += e;
                if roll(30 + k as u64) < 0.15 {
                    let n = self.rig_harm(*p, 18.0, 3);
                    self.units.tier_harm[Hull::HeatSink.index()] += n;
                    self.units.steam.push((now, *p));
                }
            }
            let keep = self.ticks(3.0);
            self.units.steam.retain(|s| now.saturating_sub(s.0) < keep);
        }
        // WILDFIRE: the fire near a forester jumps to the cutters there.
        if oc(Hull::Forester) && roll(40) < 0.3 {
            let marks: Vec<(f64, f64)> = self.units.walkers.iter().filter(|w| w.kind == crate::production::Unit::Forester).map(|w| w.laser).collect();
            if !marks.is_empty() {
                let p = marks[(roll(41) * marks.len() as f64) as usize % marks.len()];
                let n = self.rig_harm(p, 15.0, 3);
                self.units.tier_harm[Hull::Forester.index()] += n;
            }
        }
        // THRALL: each catch since the last look is rebuilt as a digging
        // cohort by the abductor for a minute: the ground round it dug loose
        // (a patch a second), and the cohort wandering into the swarm's
        // traffic (cutters near it lost now and then).
        if oc(Hull::Abductor) {
            let abd: Vec<((f64, f64), f64)> = self.units.walkers.iter().filter(|w| w.kind == crate::production::Unit::Abductor).map(|w| (w.pos, w.bag)).collect();
            let caught = abd.iter().map(|a| a.1).sum::<f64>();
            if caught > self.units.thrall_bag + 50.0 {
                if let Some(&(p, _)) = abd.first() {
                    self.units.thralls.push(Thralls { at: p, until: now + self.ticks(45.0 + 15.0 * roll(50)) });
                }
            }
            self.units.thrall_bag = caught;
            let cohorts: Vec<Thralls> = self.units.thralls.clone();
            for (k, t) in cohorts.iter().enumerate() {
                let a = t.at.1.atan2(t.at.0) + (roll(60 + k as u64) - 0.5) * 30.0 / len(t.at).max(1.0);
                let g = self.rig_ground(a);
                let r = len(g).max(1.0);
                for d in 0..3 {
                    for s in -1..=1 {
                        let c = cell_of((g.0 - g.0 / r * (d as f64 + 0.5) - g.1 / r * s as f64, g.1 - g.1 / r * (d as f64 + 0.5) + g.0 / r * s as f64));
                        self.rig_loosen(c);
                    }
                }
                if roll(70 + k as u64) < 0.1 {
                    let n = self.rig_harm(g, 20.0, 1);
                    self.units.tier_harm[Hull::Abductor.index()] += n;
                }
            }
        }
        self.units.thralls.retain(|t| t.until > now);
    }
}
