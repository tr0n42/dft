//! The run tree (Benjamin, 15 Dec 2026, docs/design/upgrade-flow.md; 22 Dec: "your only viable
//! choices in game are the weight you apply to upgrades. Your current upgrade trees would be
//! the cutters, the haulers, the storage ships, and the energy barges").
//!
//! `[research]` in the economy: branches, each a line of upgrades (nodes) unlocked in order,
//! each paid in mass and energy. Every branch is researched at once: each second research
//! draws up to `kg_per_s` and `e_per_s` (energy only above the floor and `keep_e` of the
//! reserve's size, so building comes first), shared out by the branches' weights. A node
//! paid in full is done: its factors (`mult`) multiply named numbers (`rmult`), and its
//! upgrades (`upgrade`) gain a level (a hauler lever's tier, fitted by refit). The weights
//! are the player's: from `plan` (a step from `at_min` on) until set by hand.

use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    /// Each branch's weight, its next node, and what that node has been paid (kg, E).
    pub weights: Vec<f64>,
    pub at: Vec<usize>,
    pub paid: Vec<(f64, f64)>,
    /// Nodes done: (time s, branch, node).
    pub done: Vec<(f64, usize, usize)>,
    /// The factors in force, by name.
    pub mult: std::collections::BTreeMap<String, f64>,
    /// Set by hand: the plan no longer moves the weights.
    pub manual: bool,
    /// Spent on research so far (kg, E).
    pub spent: (f64, f64),
}

/// A branch, for the panel.
#[derive(Clone, Debug)]
pub struct BranchView {
    pub name: String,
    pub weight: f64,
    /// Share of research it gets now (0..1).
    pub share: f64,
    pub done: usize,
    pub total: usize,
    /// Its next node: name, what it does, paid share of mass and of energy.
    pub next: Option<(String, String, f64, f64)>,
}

impl Sim {
    /// A factor the run tree has put in force (1 if none).
    pub fn rmult(&self, key: &str) -> f64 {
        self.research.mult.get(key).copied().unwrap_or(1.0)
    }

    pub(crate) fn research_begin(&mut self) {
        let n = self.eco.research.branch.len();
        self.research = State { weights: vec![1.0; n], at: vec![0; n], paid: vec![(0.0, 0.0); n], ..Default::default() };
        self.research_plan();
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

    /// Once a second: research draws its budget and shares it out by weight.
    pub(crate) fn research_work(&mut self) {
        if self.eco.research.branch.is_empty() || self.arrival_holds() {
            return;
        }
        if self.research.weights.len() != self.eco.research.branch.len() {
            self.research_begin();
        }
        self.research_plan();
        let spec = self.eco.research.clone();
        let live: Vec<usize> = (0..spec.branch.len()).filter(|&b| self.research.at[b] < spec.branch[b].node.len() && self.research.weights[b] > 0.0).collect();
        let wsum: f64 = live.iter().map(|&b| self.research.weights[b]).sum();
        if live.is_empty() || wsum <= 0.0 {
            return;
        }
        let kg_have = spec.kg_per_s.min(self.mass.max(0.0));
        let e_have = spec.e_per_s.min((self.energy - self.energy_floor() - spec.keep_e * self.grid.cap).max(0.0));
        for b in live {
            let share = self.research.weights[b] / wsum;
            let node = &spec.branch[b].node[self.research.at[b]];
            let (pk, pe) = self.research.paid[b];
            let gk = (share * kg_have).min((node.kg - pk).max(0.0));
            let ge = (share * e_have).min((node.e - pe).max(0.0));
            self.mass -= gk;
            self.spent_mass += gk;
            if ge > 0.0 {
                self.spend_energy(crate::energy::Use::Research, ge);
            }
            self.research.spent.0 += gk;
            self.research.spent.1 += ge;
            self.research.paid[b] = (pk + gk, pe + ge);
            if pk + gk >= node.kg - 1e-6 && pe + ge >= node.e - 1e-6 {
                self.research_done(b);
            }
        }
    }

    /// Node done in branch b: its effects in force, the branch on to its next.
    fn research_done(&mut self, b: usize) {
        let node = self.eco.research.branch[b].node[self.research.at[b]].clone();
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
        self.research.done.push((t, b, self.research.at[b]));
        self.purchases.push((t, format!("{}: {}", self.eco.research.branch[b].name, node.name)));
        self.director_log_push(format!("research: {} ({})", node.name, self.eco.research.branch[b].name));
        self.research.at[b] += 1;
        self.research.paid[b] = (0.0, 0.0);
    }

    /// The branches, for the panel.
    pub fn research_view(&self) -> Vec<BranchView> {
        let spec = &self.eco.research;
        let live: f64 = (0..spec.branch.len()).filter(|&b| self.research.at.get(b).is_some_and(|&a| a < spec.branch[b].node.len())).map(|b| self.research.weights.get(b).copied().unwrap_or(0.0)).sum();
        spec.branch
            .iter()
            .enumerate()
            .map(|(b, br)| {
                let at = self.research.at.get(b).copied().unwrap_or(0);
                let w = self.research.weights.get(b).copied().unwrap_or(0.0);
                let next = br.node.get(at).map(|n| {
                    let (pk, pe) = self.research.paid.get(b).copied().unwrap_or((0.0, 0.0));
                    (n.name.clone(), n.does.clone(), if n.kg > 0.0 { pk / n.kg } else { 1.0 }, if n.e > 0.0 { pe / n.e } else { 1.0 })
                });
                BranchView { name: br.name.clone(), weight: w, share: if live > 0.0 && next.is_some() { w / live } else { 0.0 }, done: at, total: br.node.len(), next }
            })
            .collect()
    }

    pub(super) fn research_save(&self, o: &mut crate::save::W) {
        let r = &self.research;
        o.u32(r.weights.len() as u32);
        for b in 0..r.weights.len() {
            o.f64(r.weights[b]);
            o.u32(r.at[b] as u32);
            o.f64(r.paid[b].0);
            o.f64(r.paid[b].1);
        }
        o.u32(r.done.len() as u32);
        for &(t, b, n) in &r.done {
            o.f64(t);
            o.u32(b as u32);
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
    }

    pub(super) fn research_load(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        let mut s = State::default();
        for _ in 0..r.u32()? {
            s.weights.push(r.f64()?);
            s.at.push(r.u32()? as usize);
            s.paid.push((r.f64()?, r.f64()?));
        }
        for _ in 0..r.u32()? {
            s.done.push((r.f64()?, r.u32()? as usize, r.u32()? as usize));
        }
        for _ in 0..r.u32()? {
            let k = r.text()?;
            s.mult.insert(k, r.f64()?);
        }
        s.manual = r.u8()? == 1;
        s.spent = (r.f64()?, r.f64()?);
        self.research = s;
        Ok(())
    }

    pub(super) fn research_hash(&self, mix: &mut dyn FnMut(u64)) {
        for (b, w) in self.research.weights.iter().enumerate() {
            mix(w.to_bits() ^ (self.research.at[b] as u64) << 48);
            mix((self.research.paid[b].0 + self.research.paid[b].1).to_bits());
        }
    }
}
