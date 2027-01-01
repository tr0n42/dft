//! A whole playthrough in the fast model: the survey's offers, the runs, the book (mass, cores,
//! core value), the meta tree and its capstones, the lottery, remote sites, the galaxy reset and
//! the win, with a row of statistics for every run (Benjamin, 31 Dec 2026: "I'd emphasize
//! building per-playthrough statistics").

use super::ai::{LotteryMode, MetaMode, Player, SiteMode, TargetMode};
use super::run::{self, RunResult};
use super::{Body, NodeSpec, Progression, Rng, Stats};
use std::collections::{BTreeMap, BTreeSet};

/// When the player starts a new galaxy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ResetRule {
    Never,
    /// Once it may (the class reached) and this many wall hours have passed.
    AtHours(f64),
}

/// The master swarm's book, in the model.
#[derive(Debug, Clone, Default)]
pub struct Book {
    pub mass: f64,
    pub core_n: u32,
    pub core_n_spent: u32,
    pub core_value: f64,
    pub levels: BTreeMap<String, u32>,
    pub points: u32,
    pub spins: u32,
    pub luck: f64,
    /// The largest body eaten inside the target time (kg).
    pub frontier: f64,
    /// The largest body eaten at all this galaxy (kg).
    pub biggest: f64,
    pub classes_eaten: BTreeSet<String>,
}

impl Book {
    pub fn level(&self, key: &str) -> u32 {
        self.levels.get(key).copied().unwrap_or(0)
    }
    pub fn owned(&self) -> BTreeSet<String> {
        self.levels.iter().filter(|(_, n)| **n > 0).map(|(k, _)| k.clone()).collect()
    }
    pub fn cores_free(&self) -> u32 {
        self.core_n.saturating_sub(self.core_n_spent)
    }
    pub fn capstones(&self, p: &Progression) -> u32 {
        p.node.iter().filter(|n| n.capstone && self.level(&n.key) > 0).count() as u32
    }
}

/// One run's row of statistics.
#[derive(Debug, Clone)]
pub struct Row {
    pub run: u32,
    pub galaxy: u32,
    pub wall_h: f64,
    pub class: String,
    pub radius_m: f64,
    pub mass: f64,
    pub pick: &'static str,
    pub eta_s: f64,
    pub result: RunResult,
    pub bought: Vec<String>,
    pub held_mass: f64,
    pub core_value: f64,
    pub frontier: f64,
    pub luck: f64,
    pub site_kg: f64,
    pub speed: f64,
    /// The swarm's numbers for this run (before its run tree).
    pub stats: Stats,
}

/// What a playthrough came to.
#[derive(Debug, Clone, Default)]
pub struct Summary {
    pub player: String,
    pub seed: u64,
    pub won: bool,
    pub win_h: f64,
    pub reset_h: Vec<f64>,
    pub runs: u32,
    pub wall_h: f64,
    pub bought: u32,
    pub capstones: Vec<String>,
    /// The longest stretch without buying anything (wall hours) and when it began.
    pub longest_dry_h: f64,
    pub longest_dry_at_h: f64,
    /// Wall hours to first eat each class.
    pub class_h: Vec<(String, f64)>,
    pub spins: u32,
    pub luck_cut: f64,
}

/// A body of about `mass` kg: its class by its size, its density and hardness drawn.
pub fn body_of(p: &Progression, rng: &mut Rng, mass: f64) -> Body {
    let mut pick = p.class.last().unwrap();
    for c in &p.class {
        let rho = 0.5 * (c.rho[0] + c.rho[1]);
        let r = (mass / (std::f64::consts::PI * rho)).sqrt();
        if r < c.r[1] {
            pick = c;
            break;
        }
    }
    let rho = rng.range(pick.rho);
    let hard = rng.range(pick.hard);
    let r = (mass / (std::f64::consts::PI * rho)).sqrt();
    Body { class: pick.name.clone(), radius_m: r, rho, hard, win: false }
}

pub struct Playthrough<'a> {
    pub p: &'a Progression,
    pub player: Player,
    pub seed: u64,
    pub rng: Rng,
    pub book: Book,
    pub galaxy: u32,
    /// Every rate times this (the galaxy bonus), and the starter swarm times `start`.
    pub bonus: f64,
    pub start: f64,
    pub reset: ResetRule,
    pub wall_s: f64,
    pub run_n: u32,
    pub rows: Vec<Row>,
    pub summary: Summary,
    last_buy_h: f64,
    /// A price multiplier on the whole meta tree (the sweeps), and on its mass and cores alone.
    pub price_kg: f64,
    pub price_cores: f64,
    /// And on the stage-priced nodes alone (both their mass and cores).
    pub price_stage: f64,
}

impl<'a> Playthrough<'a> {
    pub fn new(p: &'a Progression, player: Player, seed: u64, reset: ResetRule) -> Playthrough<'a> {
        let mut book = Book { frontier: p.offer.first, ..Default::default() };
        book.mass = 0.0;
        Playthrough {
            p,
            summary: Summary { player: player.name.clone(), seed, ..Default::default() },
            player,
            seed,
            rng: Rng::new(seed),
            book,
            galaxy: 0,
            bonus: 1.0,
            start: 1.0,
            reset,
            wall_s: 0.0,
            run_n: 0,
            rows: Vec::new(),
            last_buy_h: 0.0,
            price_kg: 1.0,
            price_cores: 1.0,
            price_stage: 1.0,
        }
    }

    /// The swarm's stats now: the base, every node bought, the galaxy bonus, the lottery.
    pub fn stats(&self) -> Stats {
        self.stats_with(&self.book.levels)
    }

    pub fn stats_with(&self, levels: &BTreeMap<String, u32>) -> Stats {
        let mut s = self.p.base.clone();
        for n in &self.p.node {
            s.apply(n, levels.get(&n.key).copied().unwrap_or(0));
        }
        s.y *= self.bonus;
        s.power *= self.bonus;
        s.herd *= self.bonus;
        s.x0 *= self.start;
        s.seed *= self.start;
        s.luck = self.book.luck;
        s
    }

    /// A node's next level: its price (kg, core value, whole cores).
    pub fn price(&self, n: &NodeSpec) -> (f64, f64, u32) {
        let l = self.book.level(&n.key) as i32;
        let g = n.growth.powi(l);
        let s = self.stats();
        let core_n = (n.core_n as f64 * g).round() as u32;
        if n.stage > 0.0 {
            let (m, c) = self.p.at_stage(n.stage + n.step * l as f64);
            let k = s.price * self.price_stage * self.p.prices.stage;
            return (n.w * m * k * self.price_kg, n.wc * c * k * self.price_cores, core_n);
        }
        (n.kg * g * s.price * self.price_kg, n.cores * g * s.price * self.price_cores, core_n)
    }

    pub fn reachable(&self, n: &NodeSpec) -> bool {
        self.book.level(&n.key) < n.max && n.after.iter().all(|a| self.book.level(a) > 0) && (!n.capstone || self.book.points > self.book.capstones(self.p))
    }

    pub fn affordable(&self, n: &NodeSpec) -> bool {
        let (kg, cores, core_n) = self.price(n);
        kg <= self.book.mass && cores <= self.book.core_value + 1e-9 && core_n <= self.book.cores_free()
    }

    fn pay(&mut self, n: &NodeSpec) {
        let (kg, cores, core_n) = self.price(n);
        self.book.mass -= kg;
        self.book.core_value -= cores;
        self.book.core_n_spent += core_n;
        *self.book.levels.entry(n.key.clone()).or_default() += 1;
    }

    /// The next capstone point's price (core value), if one may be bought.
    pub fn point_price(&self) -> Option<f64> {
        if self.book.points >= self.p.capstone_cap() {
            return None;
        }
        Some(self.p.capstone.cores * self.p.capstone.growth.powi(self.book.points as i32) * self.price_cores)
    }

    /// A body of about `mass` kg (its class by its size, its density and hardness drawn).
    pub fn body_of_mass(&mut self, mass: f64) -> Body {
        body_of(self.p, &mut self.rng, mass)
    }

    pub fn win_body(&self) -> Body {
        let w = &self.p.win;
        Body { class: w.class.clone(), radius_m: w.radius_m, rho: w.rho, hard: w.hard, win: true }
    }

    /// The model's own time for a body with these stats (the survey's estimate, before its error).
    pub fn eta(&self, s: &Stats, owned: &BTreeSet<String>, body: &Body) -> f64 {
        let r = run::play(self.p, s, owned, body, self.player.research);
        r.core_s.unwrap_or(self.p.time.limit_s * 2.0)
    }

    /// The mass the swarm can eat inside the offer's target time (kg): a body of its class's
    /// middling density and hardness, found by halving.
    pub fn capability(&self, s: &Stats, owned: &BTreeSet<String>) -> f64 {
        let target = self.p.offer.target_s;
        let body = |m: f64| {
            let mut pick = self.p.class.last().unwrap();
            for c in &self.p.class {
                let r = (m / (std::f64::consts::PI * 0.5 * (c.rho[0] + c.rho[1]))).sqrt();
                if r < c.r[1] {
                    pick = c;
                    break;
                }
            }
            let rho = 0.5 * (pick.rho[0] + pick.rho[1]);
            Body { class: pick.name.clone(), radius_m: (m / (std::f64::consts::PI * rho)).sqrt(), rho, hard: 0.5 * (pick.hard[0] + pick.hard[1]), win: false }
        };
        let (mut lo, mut hi) = (1.0e5_f64.ln(), 1.0e21_f64.ln());
        for _ in 0..24 {
            let mid = 0.5 * (lo + hi);
            if self.eta(s, owned, &body(mid.exp())) <= target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo.exp().max(self.p.offer.first)
    }

    /// The survey's three offers: (label, body, estimated core time).
    pub fn offers(&mut self) -> Vec<(&'static str, Body, f64)> {
        let s = self.stats();
        let owned = self.book.owned();
        // (Sized to what the swarm can eat in the target time, as a survey array would know, not
        // to the largest body eaten: a cautious player taking the easy offer still moves on.)
        let f = self.capability(&s, &owned);
        self.book.frontier = f;
        let mut out = Vec::new();
        let o = &self.p.offer;
        for (label, range, hard) in [("easy", o.easy, o.easy_hard), ("step", o.step, 1.0), ("bold", o.bold, o.bold_hard)] {
            let m = f * self.rng.log_range(range);
            let mut b = self.body_of_mass(m);
            // (Benjamin, 31 Dec: "a slightly smaller but easier planet and ... a larger or much
            // larger planet and associated difficulty".)
            b.hard *= hard;
            let err = 1.0 + s.eta_noise * (2.0 * self.rng.unit() - 1.0);
            let eta = self.eta(&s, &owned, &b) * err;
            out.push((label, b, eta));
        }
        out
    }

    /// The target module's pick.
    fn pick(&self, offers: &[(&'static str, Body, f64)]) -> usize {
        match self.player.target {
            TargetMode::Middle => 1,
            t => {
                let max = t.max_eta();
                let mut best = None;
                for (i, (_, b, eta)) in offers.iter().enumerate() {
                    if *eta <= max && best.is_none_or(|j: usize| b.mass() > offers[j].1.mass()) {
                        best = Some(i);
                    }
                }
                best.unwrap_or(0)
            }
        }
    }

    /// Shop at home with the meta module; returns what was bought.
    fn shop(&mut self) -> Vec<String> {
        let mut bought = Vec::new();
        for _ in 0..200 {
            // Capstone points: bought when one could be used now or soon.
            if let Some(pp) = self.point_price() {
                let waiting = self.p.node.iter().any(|n| n.capstone && self.book.level(&n.key) == 0 && n.after.iter().all(|a| self.book.level(a) > 0));
                if waiting && self.book.points <= self.book.capstones(self.p) && pp <= self.book.core_value {
                    self.book.core_value -= pp;
                    self.book.points += 1;
                    bought.push(format!("capstone point {}", self.book.points));
                    continue;
                }
            }
            let pick = match self.player.meta.clone() {
                MetaMode::Order => self.pick_order(),
                MetaMode::Efficient => self.pick_efficient(None),
                MetaMode::Specialist(b) => self.pick_efficient(Some(b)),
            };
            let Some(i) = pick else { break };
            let n = self.p.node[i].clone();
            let lv = self.book.level(&n.key) + 1;
            self.pay(&n);
            bought.push(if n.max > 1 { format!("{} {lv}", n.name) } else { n.name.clone() });
        }
        bought
    }

    /// The tree's order, first levels before second levels: the first in line that can be
    /// afforded (a player making no choices buys whatever lights up).
    fn pick_order(&self) -> Option<usize> {
        let mut c: Vec<usize> = (0..self.p.node.len()).filter(|&i| self.reachable(&self.p.node[i]) && self.affordable(&self.p.node[i])).collect();
        c.sort_by_key(|&i| (self.book.level(&self.p.node[i].key), i));
        c.into_iter().next()
    }

    /// The meta advisor: the affordable node that saves the most time on a body like the next
    /// step up for the share of the wallet it costs (a node that only opens others counts half
    /// its best child's saving).
    fn pick_efficient(&mut self, special: Option<String>) -> Option<usize> {
        let owned = self.book.owned();
        let s0 = self.stats();
        let m = self.capability(&s0, &owned) * 1.7;
        let probe = body_of(self.p, &mut Rng::new(self.seed ^ ((self.run_n as u64) << 20) ^ 0x5EED), m);
        let t0 = self.eta(&s0, &owned, &probe);
        let mut best: Option<(usize, f64)> = None;
        for i in 0..self.p.node.len() {
            let n = &self.p.node[i];
            if !self.reachable(n) || !self.affordable(n) {
                continue;
            }
            // (A specialist takes its own branch's capstone before any other.)
            if let Some(b) = &special {
                let own_done = self.p.node.iter().any(|c| c.capstone && &c.branch == b && self.book.level(&c.key) > 0);
                if n.capstone && &n.branch != b && !own_done {
                    continue;
                }
            }
            let gain = |pt: &Playthrough, levels: &BTreeMap<String, u32>| -> f64 {
                let s = pt.stats_with(levels);
                let owned: BTreeSet<String> = levels.iter().filter(|(_, v)| **v > 0).map(|(k, _)| k.clone()).collect();
                let t = pt.eta(&s, &owned, &probe);
                ((t0 - t) / t0).max(0.0) + if s.speed > s0.speed { 0.5 * (1.0 - s0.speed / s.speed) } else { 0.0 } + 0.02 * (s.carry / s0.carry).ln().max(0.0) + 0.05 * (s.home / s0.home).ln().max(0.0) + 0.05 * (s.sites - s0.sites).max(0.0) + 0.02 * (s.cores / s0.cores).ln().max(0.0)
            };
            let mut levels = self.book.levels.clone();
            *levels.entry(n.key.clone()).or_default() += 1;
            let mut g = gain(self, &levels);
            // (A gate: half the best of what it opens.)
            for c in self.p.node.iter().filter(|c| c.after.contains(&n.key) && !c.capstone) {
                let mut l2 = levels.clone();
                *l2.entry(c.key.clone()).or_default() += 1;
                g = g.max(0.5 * gain(self, &l2));
            }
            if g <= 1e-4 {
                // Nothing measurable: bought only when nothing else is (cheap gates, unlocks for later).
                g = 1e-4;
            }
            if let Some(b) = &special {
                if &n.branch == b {
                    g *= 2.0;
                }
            }
            let (kg, cores, core_n) = self.price(n);
            let cost = kg / self.book.mass.max(1.0) + cores / self.book.core_value.max(1.0) + core_n as f64 / (self.book.cores_free() as f64).max(1.0);
            let score = g / cost.max(1e-6);
            if best.is_none_or(|(_, b)| score > b) {
                best = Some((i, score));
            }
        }
        best.map(|(i, _)| i)
    }

    /// The lottery module, after shopping.
    fn lottery(&mut self) -> u32 {
        if self.player.lottery == LotteryMode::None {
            return 0;
        }
        let l = &self.p.lottery;
        let mut n = 0;
        loop {
            let cost = l.cores * l.growth.powi(self.book.spins as i32) * self.price_cores;
            let budget = if self.player.lottery == LotteryMode::All { 1.0 } else { 0.25 };
            if cost > budget * self.book.core_value {
                break;
            }
            self.book.core_value -= cost;
            self.book.spins += 1;
            if self.rng.unit() < l.win {
                self.book.luck += 1.0;
            }
            n += 1;
        }
        n
    }

    /// Whether the galaxy may be reset now (a body of the class eaten).
    pub fn may_reset(&self) -> bool {
        let want = self.p.class.iter().position(|c| c.name == self.p.galaxy.after_class).unwrap_or(usize::MAX);
        self.book.classes_eaten.iter().any(|c| self.p.class.iter().position(|k| &k.name == c).is_some_and(|i| i >= want))
    }

    fn new_galaxy(&mut self) {
        let decades = (self.book.biggest / 1e6).log10().max(0.0);
        // (Each galaxy's bonus from the largest body the last one ate.)
        self.bonus = 1.0 + self.p.galaxy.bonus_per_decade * decades;
        self.start = self.p.galaxy.start_mult;
        self.galaxy += 1;
        self.summary.reset_h.push(self.wall_s / 3600.0);
        // (The swarm's memory: with `keep_known`, everything today's game has, the early chain
        // and the hull line, stays bought; the meta tree past it starts over.)
        let kept: BTreeMap<String, u32> = if self.p.galaxy.keep_known {
            self.book.levels.iter().filter(|(k, _)| self.p.node(k).is_some_and(|n| n.real)).map(|(k, v)| (k.clone(), *v)).collect()
        } else {
            BTreeMap::new()
        };
        let core_n_spent = kept.iter().map(|(k, v)| self.p.node(k).map_or(0, |n| n.core_n * v)).sum::<u32>();
        self.book = Book { frontier: self.p.offer.first, levels: kept, core_n_spent: 0, ..Default::default() };
        let _ = core_n_spent;
    }

    /// Play until the win or `max_h` wall hours.
    pub fn play(&mut self, max_h: f64) -> &Summary {
        let mut dry_since = 0.0;
        while self.wall_s < max_h * 3600.0 {
            self.run_n += 1;
            let s = self.stats();
            let owned = self.book.owned();
            // The win body, once the swarm could take its core in time by the estimate.
            let win = self.win_body();
            let win_eta = if self.may_reset() || self.galaxy > 0 { self.eta(&s, &owned, &win) } else { f64::INFINITY };
            let (pick, body, eta) = if win_eta <= self.p.win.core_s {
                ("win", win, win_eta)
            } else {
                let offers = self.offers();
                let i = self.pick(&offers);
                offers[i].clone()
            };
            let r = run::play(self.p, &s, &owned, &body, self.player.research);
            let speed = s.speed.max(1.0);
            let home_s = if self.player.home_ai { self.p.time.home_s_ai } else { self.p.time.home_s_player };
            self.wall_s += r.game_s / speed + self.p.time.travel_s + home_s;

            // Remote sites run alongside, on easy bodies.
            let site_kg = self.sites_work(r.home_kg, &s);

            // The book.
            self.book.mass += r.home_kg + site_kg;
            let mass = body.mass();
            if let Some(c) = r.core_s {
                self.book.core_n += 1;
                let class = self.p.class(&body.class).unwrap_or(&self.p.class[0]);
                self.book.core_value += class.core * (body.radius_m / class.r[0]).max(1.0).powf(self.p.offer.core_size_power) * s.cores;
                self.book.classes_eaten.insert(body.class.clone());
                self.book.biggest = self.book.biggest.max(mass);
                if c <= self.p.offer.target_s && mass > self.book.frontier {
                    self.book.frontier = mass;
                }
                if body.win && c <= self.p.win.core_s {
                    self.summary.won = true;
                    self.summary.win_h = self.wall_s / 3600.0;
                }
                if !self.summary.class_h.iter().any(|(k, _)| k == &body.class) && self.galaxy == 0 {
                    self.summary.class_h.push((body.class.clone(), self.wall_s / 3600.0));
                }
            }
            let mut bought = self.shop();
            let spins = self.lottery();
            if spins > 0 {
                bought.push(format!("{spins} spins"));
            }
            let h = self.wall_s / 3600.0;
            let real_buys = bought.iter().filter(|b| !b.ends_with("spins")).count();
            if real_buys > 0 {
                self.summary.bought += real_buys as u32;
                if h - dry_since > self.summary.longest_dry_h {
                    self.summary.longest_dry_h = h - dry_since;
                    self.summary.longest_dry_at_h = dry_since;
                }
                dry_since = h;
                self.last_buy_h = h;
            }
            self.rows.push(Row {
                run: self.run_n,
                galaxy: self.galaxy,
                wall_h: h,
                class: body.class.clone(),
                radius_m: body.radius_m,
                mass,
                pick,
                eta_s: eta,
                result: r,
                bought,
                held_mass: self.book.mass,
                core_value: self.book.core_value,
                frontier: self.book.frontier,
                luck: self.book.luck,
                site_kg,
                speed,
                stats: s.clone(),
            });
            if self.summary.won {
                break;
            }
            if let ResetRule::AtHours(at) = self.reset {
                if self.galaxy == 0 && h >= at && self.may_reset() {
                    self.summary.capstones = self.capstone_names();
                    self.new_galaxy();
                }
            }
        }
        self.summary.runs = self.run_n;
        self.summary.wall_h = self.wall_s / 3600.0;
        self.summary.spins = self.book.spins;
        self.summary.luck_cut = 1.0 - 1.0 / self.stats().luck_mult(&self.p.lottery);
        let caps = self.capstone_names();
        if !caps.is_empty() {
            self.summary.capstones = caps;
        }
        &self.summary
    }

    fn capstone_names(&self) -> Vec<String> {
        self.p.node.iter().filter(|n| n.capstone && self.book.level(&n.key) > 0).map(|n| n.name.clone()).collect()
    }

    /// The remote sites over the main run: their mass home (kg). Each brings `site_yield` of
    /// what the main run brought (a smaller swarm on easier bodies, its freighter's loads); half
    /// that when it waits for the player to relaunch it from home (Benjamin, 31 Dec: "managing
    /// multiple planets" versus a player who doesn't).
    fn sites_work(&mut self, main_home_kg: f64, s: &Stats) -> f64 {
        let n = s.sites.floor().max(0.0);
        let share = match self.player.sites {
            SiteMode::Prompt => 1.0,
            SiteMode::AtHome => 0.5,
        };
        n * s.site_yield * share * main_home_kg
    }
}
