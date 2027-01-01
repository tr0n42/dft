//! The run tree (Benjamin, 15 Dec 2026, docs/design/upgrade-flow.md; 22 Dec: "your only viable
//! choices in game are the weight you apply to upgrades"; "under the cutter, we'd have sub
//! branches for cutting power, matter compression, etc. Each of these nodes would have it's
//! associate levels underneath"; "upgrades only start costing currencies when they would have an
//! effect like faster drilling speed or whatnot").
//!
//! `[research]` in the economy: branches (a kind of drone or research), each with lines (its
//! sub-branches), each line a run of levels unlocked in order, each level paid in mass and
//! energy. A line may wait on another of its branch (`after = "Cutting power:2"`), so the tree
//! grows as it is researched. Every branch is researched at once: each second research draws up
//! to `kg_per_s` and `e_per_s`, or `kg_share` and `e_share` of what the swarm mines and makes
//! when more (energy only above the floor and `keep_e` of the reserve's size),
//! shared out by the branches' weights, a branch's share evenly over its lines at work. A line is
//! at work only while its next level would do something (no cutter upgrades before there are
//! cutters, no barge upgrades before there is a barge): until then it costs nothing and its share
//! goes to the rest. A level paid in full is done: its factors (`mult`) multiply named numbers
//! (`rmult`), and its upgrades (`upgrade`) gain a level (a hauler lever's tier, fitted by refit).
//! The weights are the player's: from `plan` until set by hand (the upgrade tree page's clicks).

use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// Each branch's weight.
    pub weights: Vec<f64>,
    /// Each line's next level and what that level has been paid (kg, E), by branch then line.
    pub at: Vec<Vec<usize>>,
    pub paid: Vec<Vec<(f64, f64)>>,
    /// Levels done: (time s, branch, line, level).
    pub done: Vec<(f64, usize, usize, usize)>,
    /// The factors in force, by name.
    pub mult: std::collections::BTreeMap<String, f64>,
    /// Set by hand: the plan no longer moves the weights.
    pub manual: bool,
    /// Spent on research so far (kg, E).
    pub spent: (f64, f64),
    /// The in-run AI module sets the weights (every 30 s, `auto_research_weights`).
    pub auto: bool,
}

/// A level, for the tree page: its name, what it does, the share of its mass and energy paid,
/// and whether it would do anything now (if not, it waits and costs nothing).
#[derive(Clone, Debug)]
pub struct LevelView {
    pub name: String,
    pub does: String,
    pub paid_kg: f64,
    pub paid_e: f64,
    pub applies: bool,
    /// What it costs in all (kg, E).
    pub kg: f64,
    pub e: f64,
}

/// A line (sub-branch), for the tree page.
#[derive(Clone, Debug)]
pub struct LineView {
    pub name: String,
    /// Whether it is open yet (its `after` met).
    pub open: bool,
    /// Its levels done (name, what it did), the one being researched, and the one after (greyed).
    pub done: Vec<(String, String)>,
    pub next: Option<LevelView>,
    pub after: Option<String>,
    /// What the one after does.
    pub after_does: Option<String>,
    pub total: usize,
}

/// A branch, for the panel and the tree page.
#[derive(Clone, Debug)]
pub struct BranchView {
    pub name: String,
    pub weight: f64,
    /// Share of research it gets now (0..1).
    pub share: f64,
    /// Levels done and in all, over its lines.
    pub done: usize,
    pub total: usize,
    pub lines: Vec<LineView>,
    /// The first of its lines at work: name, what it does, paid share of mass and of energy.
    pub next: Option<(String, String, f64, f64)>,
}

impl Sim {
    /// A factor the run tree has put in force (1 if none).
    pub fn rmult(&self, key: &str) -> f64 {
        self.research.mult.get(key).copied().unwrap_or(1.0)
    }

    /// How many branches can be researched (`research.paths`, 0 all).
    fn research_paths(&self) -> usize {
        let n = self.eco.research.branch.len();
        if self.eco.research.paths == 0 { n } else { self.eco.research.paths.min(n) }
    }

    pub(crate) fn research_begin(&mut self) {
        let spec = &self.eco.research;
        let n = spec.branch.len();
        self.research = State {
            weights: vec![1.0; n],
            at: spec.branch.iter().map(|b| vec![0; b.line.len()]).collect(),
            paid: spec.branch.iter().map(|b| vec![(0.0, 0.0); b.line.len()]).collect(),
            ..Default::default()
        };
        self.research_plan();
    }

    /// The in-run AI module's weights (Benjamin, 31 Dec 2026: "Perhaps the player doesn't want to
    /// make in-game choices... he enables the in run AI to do it for him"): each branch weighted
    /// by how soon its next level comes (the inverse of what it still needs, energy and mass
    /// alike), so levels land as often as they can; while the store is near empty, the energy
    /// branch counts double. A branch with nothing at work gets none.
    pub fn auto_research_weights(&self) -> Vec<f64> {
        let short = self.energy < 0.15 * self.grid.cap.max(1.0);
        let view = self.research_view();
        let mut w: Vec<f64> = view
            .iter()
            .map(|b| {
                let left = b
                    .lines
                    .iter()
                    .filter_map(|l| l.next.as_ref().filter(|n| n.applies))
                    .map(|n| (n.e - n.paid_e).max(1.0) + (n.kg - n.paid_kg).max(0.0) * 0.5)
                    .fold(f64::INFINITY, f64::min);
                if !left.is_finite() {
                    return 0.0;
                }
                let k = if short && b.name == "energy" { 2.0 } else { 1.0 };
                k / left
            })
            .collect();
        let top = w.iter().cloned().fold(0.0, f64::max);
        if top > 0.0 {
            for x in w.iter_mut() {
                *x = (4.0 * *x / top).max(if *x > 0.0 { 0.25 } else { 0.0 });
            }
        }
        w
    }

    /// The player's weights, by branch (in the tree's order): the plan stops moving them.
    pub fn set_research_weights(&mut self, w: &[f64]) {
        for (i, v) in w.iter().enumerate().take(self.research.weights.len()) {
            self.research.weights[i] = v.max(0.0);
        }
        self.research.manual = true;
    }

    /// The plan's weights for now.
    fn research_plan(&mut self) {
        if self.research.manual {
            return;
        }
        let t = self.time() / 60.0;
        let Some(step) = self.eco.research.plan.iter().filter(|s| s.at_min <= t + 1e-9).last() else { return };
        for (i, b) in self.eco.research.branch.iter().enumerate() {
            self.research.weights[i] = step.weights.get(&b.name).copied().unwrap_or(0.0).max(0.0);
        }
    }

    /// Whether line l of branch b is open (its `after` met).
    fn line_open(&self, b: usize, l: usize) -> bool {
        let br = &self.eco.research.branch[b];
        let Some(after) = &br.line[l].after else { return true };
        let (name, n) = after.rsplit_once(':').map(|(a, n)| (a.trim(), n.trim().parse::<usize>().unwrap_or(1))).unwrap_or((after.trim(), 1));
        br.line.iter().position(|x| x.name == name).is_some_and(|k| self.research.at[b][k] >= n)
    }

    /// Whether a level would do anything now: each of its factors and upgrades acts on something
    /// the swarm has (cutters, haulers, cargo ships, a barge, the furnace). Any one is enough.
    fn level_applies(&self, node: &crate::economy::ResearchNode) -> bool {
        let haulers = || self.haulers.iter().any(|h| h.alive);
        let has = |key: &str| -> bool {
            match key.split('.').next().unwrap_or("") {
                "cutter" => self.harvesters_alive() > 0,
                "hauler" => haulers(),
                "cargo" => self.eco.storage.enabled && !self.cargo_ships.is_empty(),
                "furnace" => self.eco.furnace.enabled && self.eco.accumulator.enabled,
                "energy" => !self.store.ships.is_empty(),
                _ => self.hull_research_live(key).unwrap_or(true),
            }
        };
        let ups = node.upgrade.iter().any(|u| match self.eco.upgrade.iter().find(|x| &x.name == u).and_then(|x| x.lever.as_deref()) {
            Some(l) => has(l),
            None => true,
        });
        node.mult.keys().any(|k| has(k)) || ups || (node.mult.is_empty() && node.upgrade.is_empty())
    }

    /// The lines researchable in branch b: open, not finished, their next level doing
    /// something. Cheapest to finish first.
    fn lines_researchable(&self, b: usize) -> Vec<usize> {
        let br = &self.eco.research.branch[b];
        let mut v: Vec<usize> = (0..br.line.len()).filter(|&l| self.research.at[b][l] < br.line[l].level.len() && self.line_open(b, l) && self.level_applies(&br.line[l].level[self.research.at[b][l]])).collect();
        let left = |l: usize| {
            let n = &br.line[l].level[self.research.at[b][l]];
            let (pk, pe) = self.research.paid[b][l];
            (n.e - pe).max(0.0) + (n.kg - pk).max(0.0) * 0.001
        };
        v.sort_by(|&x, &y| left(x).total_cmp(&left(y)).then(x.cmp(&y)));
        v
    }

    /// The line at work in branch b: its cheapest researchable level (the swarm researches the
    /// nearest upgrade first: split evenly over its lines, a branch paid for its dear levels
    /// alongside its cheap ones and every plan took six minutes longer).
    fn lines_at_work(&self, b: usize) -> Vec<usize> {
        self.lines_researchable(b).into_iter().take(1).collect()
    }

    /// Once a second: research draws its budget and shares it out by weight.
    pub(crate) fn research_work(&mut self) {
        if self.eco.research.branch.is_empty() || self.arrival_holds() || self.exiting() {
            return;
        }
        if self.research.weights.len() != self.eco.research.branch.len() {
            self.research_begin();
        }
        self.research_plan();
        if self.research.auto && self.tick % self.ticks(30.0).max(1) == 0 {
            let w = self.auto_research_weights();
            for (i, v) in w.iter().enumerate().take(self.research.weights.len()) {
                self.research.weights[i] = *v;
            }
        }
        let spec = self.eco.research.clone();
        let work: Vec<(usize, Vec<usize>)> = (0..self.research_paths()).filter(|&b| self.research.weights[b] > 0.0).map(|b| (b, self.lines_at_work(b))).filter(|(_, l)| !l.is_empty()).collect();
        let wsum: f64 = work.iter().map(|(b, _)| self.research.weights[*b]).sum();
        let mined = self.samples.last().map_or(0.0, |s| s.mass_rate);
        let made: f64 = self.grid.made_rate.iter().sum();
        // (DFT_RESDBG=1: every 20 game seconds, what research could draw and why not.)
        if crate::flag!("DFT_RESDBG") && self.tick % self.ticks(20.0).max(1) == 0 {
            eprintln!("resdbg {:.0} s: work {} mass {:.0} kg energy {:.0} keep {:.0} floor {:.0} made {:.1}/s mined {:.1} kg/s cutters {}", self.time(), work.len(), self.mass, self.energy, self.upkeep() + 1.0, self.energy_floor(), made, mined, self.harvesters_alive());
        }
        if work.is_empty() || wsum <= 0.0 {
            return;
        }
        let kg_have = spec.kg_per_s.max(spec.kg_share * mined).min(self.mass.max(0.0));
        let e_have = spec.e_per_s.max(spec.e_share * made).min((self.energy - self.energy_floor() - spec.keep_e * self.grid.cap).max(0.0));
        for (b, lines) in work {
            let share = self.research.weights[b] / wsum / lines.len() as f64;
            for l in lines {
                let node = &spec.branch[b].line[l].level[self.research.at[b][l]];
                let (pk, pe) = self.research.paid[b][l];
                let gk = (share * kg_have).min((node.kg - pk).max(0.0));
                let ge = (share * e_have).min((node.e - pe).max(0.0));
                self.mass -= gk;
                self.spent_mass += gk;
                if ge > 0.0 {
                    self.spend_energy(crate::energy::Use::Research, ge);
                }
                self.research.spent.0 += gk;
                self.research.spent.1 += ge;
                self.research.paid[b][l] = (pk + gk, pe + ge);
                if pk + gk >= node.kg - 1e-6 && pe + ge >= node.e - 1e-6 {
                    self.research_done(b, l);
                }
            }
        }
    }

    /// Line l of branch b has its next level done: its effects in force, the line on to its next.
    fn research_done(&mut self, b: usize, l: usize) {
        let at = self.research.at[b][l];
        let node = self.eco.research.branch[b].line[l].level[at].clone();
        for (k, m) in &node.mult {
            *self.research.mult.entry(k.clone()).or_insert(1.0) *= m;
        }
        for u in &node.upgrade {
            if let Some(i) = self.eco.upgrade.iter().position(|x| &x.name == u) {
                self.levels[i] += 1;
            }
        }
        if !node.upgrade.is_empty() {
            self.up_cached_cargo = self.up("cargo pods") * self.perk_cargo;
            self.update_hauler_tiers();
            self.update_sense();
        }
        // (The reserve's size may have changed: energy ships' cells.)
        if node.mult.keys().any(|k| k.starts_with("energy.")) && self.eco.accumulator.enabled {
            self.grid.cap = self.swarm_cache() + self.store.cap(self.seg_e(), self.cell_mult(), self.cell_level());
        }
        let t = self.time();
        let br = &self.eco.research.branch[b];
        self.purchases.push((t, format!("{}: {}", br.name, node.name)));
        let msg = format!("research: {} ({}, {})", node.name, br.line[l].name, br.name);
        self.director_log_push(msg);
        self.research.done.push((t, b, l, at));
        self.research.at[b][l] += 1;
        self.research.paid[b][l] = (0.0, 0.0);
    }

    /// The name of a level done, for reports: "cutters: Serrated heads".
    pub fn research_done_name(&self, b: usize, l: usize, level: usize) -> String {
        let br = &self.eco.research.branch[b];
        format!("{}: {}", br.name, br.line[l].level[level].name)
    }

    /// The steps research is shared out in (10 for now: tenths).
    pub fn research_steps(&self) -> u32 {
        if self.eco.research.steps == 0 { 10 } else { self.eco.research.steps }
    }

    /// The branches, for the panel and the tree page (only the paths the swarm can take).
    pub fn research_view(&self) -> Vec<BranchView> {
        let spec = &self.eco.research;
        if self.research.at.len() != spec.branch.len() {
            return Vec::new();
        }
        let n = self.research_paths();
        let work: Vec<Vec<usize>> = (0..n).map(|b| self.lines_at_work(b)).collect();
        let live: f64 = (0..n).filter(|&b| !work[b].is_empty()).map(|b| self.research.weights[b]).sum();
        (0..n)
            .map(|b| {
                let br = &spec.branch[b];
                let w = self.research.weights[b];
                let lines: Vec<LineView> = br
                    .line
                    .iter()
                    .enumerate()
                    .map(|(l, ln)| {
                        let at = self.research.at[b][l];
                        let (pk, pe) = self.research.paid[b][l];
                        LineView {
                            name: ln.name.clone(),
                            open: self.line_open(b, l),
                            done: ln.level[..at.min(ln.level.len())].iter().map(|x| (x.name.clone(), x.does.clone())).collect(),
                            next: ln.level.get(at).map(|x| LevelView { name: x.name.clone(), does: x.does.clone(), paid_kg: if x.kg > 0.0 { pk / x.kg } else { 1.0 }, paid_e: if x.e > 0.0 { pe / x.e } else { 1.0 }, applies: self.level_applies(x), kg: x.kg, e: x.e }),
                            after: ln.level.get(at + 1).map(|x| x.name.clone()),
                            after_does: ln.level.get(at + 1).map(|x| x.does.clone()),
                            total: ln.level.len(),
                        }
                    })
                    .collect();
                let next = work[b].first().and_then(|&l| lines[l].next.as_ref().map(|v| (v.name.clone(), v.does.clone(), v.paid_kg, v.paid_e)));
                BranchView {
                    name: br.name.clone(),
                    weight: w,
                    share: if live > 0.0 && !work[b].is_empty() { w / live } else { 0.0 },
                    done: self.research.at[b].iter().sum(),
                    total: br.line.iter().map(|x| x.level.len()).sum(),
                    lines,
                    next,
                }
            })
            .collect()
    }

    pub(super) fn research_save(&self, o: &mut crate::save::W) {
        let r = &self.research;
        o.u32(r.weights.len() as u32);
        for b in 0..r.weights.len() {
            o.f64(r.weights[b]);
            o.u32(r.at[b].len() as u32);
            for l in 0..r.at[b].len() {
                o.u32(r.at[b][l] as u32);
                o.f64(r.paid[b][l].0);
                o.f64(r.paid[b][l].1);
            }
        }
        o.u32(r.done.len() as u32);
        for &(t, b, l, n) in &r.done {
            o.f64(t);
            o.u32(b as u32);
            o.u32(l as u32);
            o.u32(n as u32);
        }
        o.u32(r.mult.len() as u32);
        for (k, v) in &r.mult {
            o.text(k);
            o.f64(*v);
        }
        o.u8(r.manual as u8);
        o.f64(r.spent.0);
        o.f64(r.spent.1);
        o.u8(r.auto as u8);
    }

    pub(super) fn research_load(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        let mut s = State::default();
        for _ in 0..r.u32()? {
            s.weights.push(r.f64()?);
            let (mut at, mut paid) = (Vec::new(), Vec::new());
            for _ in 0..r.u32()? {
                at.push(r.u32()? as usize);
                paid.push((r.f64()?, r.f64()?));
            }
            s.at.push(at);
            s.paid.push(paid);
        }
        for _ in 0..r.u32()? {
            s.done.push((r.f64()?, r.u32()? as usize, r.u32()? as usize, r.u32()? as usize));
        }
        for _ in 0..r.u32()? {
            let k = r.text()?;
            s.mult.insert(k, r.f64()?);
        }
        s.manual = r.u8()? == 1;
        s.spent = (r.f64()?, r.f64()?);
        s.auto = r.u8()? == 1;
        self.research = s;
        Ok(())
    }

    /// The in-run AI module on or off (a recorded input).
    pub fn set_auto_research(&mut self, on: bool) {
        self.research.auto = on;
        if on {
            self.research.manual = true;
            let w = self.auto_research_weights();
            for (i, v) in w.iter().enumerate().take(self.research.weights.len()) {
                self.research.weights[i] = *v;
            }
        }
    }

    pub(super) fn research_hash(&self, mix: &mut dyn FnMut(u64)) {
        mix(self.research.auto as u64);
        for (b, w) in self.research.weights.iter().enumerate() {
            mix(w.to_bits());
            for (l, &at) in self.research.at[b].iter().enumerate() {
                mix((at as u64) << 48 ^ (self.research.paid[b][l].0 + self.research.paid[b][l].1).to_bits());
            }
        }
    }
}
