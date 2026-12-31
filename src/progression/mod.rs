//! The 100-hour playthrough as a fast model (Benjamin, 31 Dec 2026: "I plan on this game being a
//! 100h experience start to finish with the option to reset around the 60 hours mark (new
//! galaxy). run some sims to determine various runtimes with various pricing on various levers
//! between the meta tree, in game tech tree, research selections, etc."). The data and how a run
//! works: data/progression.toml; the design: docs/design/progression-100h.md.
//!
//! - `run`: one run on one body, in a few hundred steps.
//! - `play`: a whole playthrough: offers, runs, the book, the meta tree, capstones, the lottery,
//!   remote sites, the galaxy reset, the win; and its statistics.
//! - `ai`: the plug-in players, one module per kind of choice.

pub mod ai;
pub mod play;
pub mod run;

use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
pub struct TimeSpec {
    pub home_s_player: f64,
    pub home_s_ai: f64,
    pub travel_s: f64,
    pub exit_s: f64,
    pub limit_s: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OfferSpec {
    pub easy: [f64; 2],
    pub step: [f64; 2],
    pub bold: [f64; 2],
    pub first: f64,
    pub target_s: f64,
    /// Hardness times this for the easy offer and the bold one.
    pub easy_hard: f64,
    pub bold_hard: f64,
    /// A core's value grows as the body's radius over its class's smallest to this power.
    pub core_size_power: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ClassSpec {
    pub name: String,
    pub r: [f64; 2],
    pub rho: [f64; 2],
    pub hard: [f64; 2],
    pub core: f64,
    #[serde(default)]
    pub needs: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GateSpec {
    pub penalty: f64,
    pub y_penalty: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WinSpec {
    pub radius_m: f64,
    pub rho: f64,
    pub hard: f64,
    pub class: String,
    pub core_s: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CapstoneSpec {
    pub share: f64,
    pub cores: f64,
    pub growth: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LotterySpec {
    pub cores: f64,
    pub growth: f64,
    pub win: f64,
    pub max_cut: f64,
    pub k: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GalaxySpec {
    pub after_class: String,
    pub bonus_per_decade: f64,
    pub start_mult: f64,
    /// Everything today's game has (the early chain, the hull line) stays bought.
    #[serde(default)]
    pub keep_known: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ResearchSpec {
    pub name: String,
    pub needs: String,
    pub stat: String,
    pub per: f64,
    /// The first level's cost (E).
    pub e: f64,
    pub growth: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BranchSpec {
    pub name: String,
    #[serde(default)]
    pub does: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NodeSpec {
    pub key: String,
    pub name: String,
    pub branch: String,
    #[serde(default)]
    pub after: Vec<String>,
    #[serde(default)]
    pub kg: f64,
    #[serde(default)]
    pub cores: f64,
    #[serde(default)]
    pub core_n: u32,
    #[serde(default = "one")]
    pub growth: f64,
    #[serde(default = "one_u")]
    pub max: u32,
    #[serde(default)]
    pub mul: BTreeMap<String, f64>,
    #[serde(default)]
    pub add: BTreeMap<String, f64>,
    #[serde(default)]
    pub max_set: BTreeMap<String, f64>,
    #[serde(default)]
    pub capstone: bool,
    #[serde(default)]
    pub real: bool,
    #[serde(default)]
    pub does: String,
    /// Priced by stage (0: by kg and cores above): where on the journey (1-8), its price in that
    /// stage's typical bodies (w) and core value a run (wc), each next level `step` further on.
    #[serde(default)]
    pub stage: f64,
    #[serde(default)]
    pub w: f64,
    #[serde(default)]
    pub wc: f64,
    #[serde(default)]
    pub step: f64,
}

/// Global price levels.
#[derive(Debug, Clone, Deserialize)]
pub struct PricesSpec {
    /// Every stage-priced node's price times this.
    pub stage: f64,
}

/// A stage of the journey: a typical body's mass there and the core value a run brings.
#[derive(Debug, Clone, Deserialize)]
pub struct StageSpec {
    pub mass: f64,
    pub cores: f64,
}

fn one() -> f64 {
    1.0
}
fn one_u() -> u32 {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProfileSpec {
    pub name: String,
    pub research: String,
    pub target: String,
    pub meta: String,
    pub lottery: String,
    pub sites: String,
    pub home: String,
}

/// data/progression.toml.
#[derive(Debug, Clone, Deserialize)]
pub struct Progression {
    pub time: TimeSpec,
    pub base: Stats,
    pub offer: OfferSpec,
    pub class: Vec<ClassSpec>,
    pub gate: GateSpec,
    pub win: WinSpec,
    pub capstone: CapstoneSpec,
    pub lottery: LotterySpec,
    pub galaxy: GalaxySpec,
    pub research: Vec<ResearchSpec>,
    pub branch: Vec<BranchSpec>,
    pub prices: PricesSpec,
    pub stage: Vec<StageSpec>,
    pub node: Vec<NodeSpec>,
    pub profile: Vec<ProfileSpec>,
}

impl Progression {
    pub fn load(path: &std::path::Path) -> Result<Progression, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let p: Progression = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        p.check()?;
        Ok(p)
    }

    /// Every `after` and `needs` names a node, every stat a stat, every branch a branch.
    pub fn check(&self) -> Result<(), String> {
        let keys: std::collections::BTreeSet<&str> = self.node.iter().map(|n| n.key.as_str()).collect();
        let branches: std::collections::BTreeSet<&str> = self.branch.iter().map(|b| b.name.as_str()).collect();
        let probe = Stats::default();
        for n in &self.node {
            for a in &n.after {
                if !keys.contains(a.as_str()) {
                    return Err(format!("node {}: after {a}: no such node", n.key));
                }
            }
            if !branches.contains(n.branch.as_str()) {
                return Err(format!("node {}: no branch {}", n.key, n.branch));
            }
            for s in n.mul.keys().chain(n.add.keys()).chain(n.max_set.keys()) {
                if probe.get(s).is_none() {
                    return Err(format!("node {}: no stat {s}", n.key));
                }
            }
        }
        for r in &self.research {
            if !keys.contains(r.needs.as_str()) {
                return Err(format!("research {}: needs {}: no such node", r.name, r.needs));
            }
            if probe.get(&r.stat).is_none() {
                return Err(format!("research {}: no stat {}", r.name, r.stat));
            }
        }
        for c in &self.class {
            for k in &c.needs {
                if !keys.contains(k.as_str()) {
                    return Err(format!("class {}: needs {k}: no such node", c.name));
                }
            }
        }
        Ok(())
    }

    /// A stage's typical body mass and core value a run, between stages log-linear (1-based);
    /// past the last stage on at the last step's rate (levelled nodes run on for ever).
    pub fn at_stage(&self, st: f64) -> (f64, f64) {
        let n = self.stage.len();
        if n < 2 {
            return self.stage.first().map_or((0.0, 0.0), |s| (s.mass, s.cores));
        }
        let x = (st - 1.0).max(0.0);
        let i = (x.floor() as usize).min(n - 2);
        let f = x - i as f64;
        let (a, b) = (&self.stage[i], &self.stage[i + 1]);
        let lerp = |u: f64, v: f64| (u.ln() + (v.ln() - u.ln()) * f).exp();
        (lerp(a.mass, b.mass), lerp(a.cores, b.cores))
    }

    pub fn node(&self, key: &str) -> Option<&NodeSpec> {
        self.node.iter().find(|n| n.key == key)
    }

    pub fn class(&self, name: &str) -> Option<&ClassSpec> {
        self.class.iter().find(|c| c.name == name)
    }

    /// The class a body of this radius belongs to.
    pub fn class_of(&self, r: f64) -> &ClassSpec {
        self.class.iter().find(|c| r < c.r[1]).unwrap_or_else(|| self.class.last().unwrap())
    }

    /// How many capstones a galaxy allows (Benjamin, 31 Dec: "perhaps 1/3 of the total tech
    /// branches' worth").
    pub fn capstone_cap(&self) -> u32 {
        let n = self.node.iter().filter(|n| n.capstone).count() as f64;
        (n * self.capstone.share).round().max(1.0) as u32
    }
}

/// What a swarm can do: every number a run reads, before the run tree's levels.
#[derive(Debug, Clone, Deserialize, Default, PartialEq)]
pub struct Stats {
    pub x0: f64,
    pub seed: f64,
    pub cache: f64,
    pub power: f64,
    pub herd: f64,
    pub e_kg: f64,
    pub y: f64,
    pub loss: f64,
    pub cover: f64,
    pub depth: f64,
    pub core_share: f64,
    pub hard: f64,
    pub research: f64,
    pub paths: f64,
    pub carry: f64,
    pub home: f64,
    pub cores: f64,
    pub speed: f64,
    pub sites: f64,
    pub site_yield: f64,
    pub eta_noise: f64,
    pub price: f64,
    pub luck: f64,
}

macro_rules! stat_fields {
    ($m:ident) => {
        $m!(x0, seed, cache, power, herd, e_kg, y, loss, cover, depth, core_share, hard, research, paths, carry, home, cores, speed, sites, site_yield, eta_noise, price, luck)
    };
}

impl Stats {
    pub fn get(&self, name: &str) -> Option<f64> {
        macro_rules! g {
            ($($f:ident),*) => {
                match name {
                    $(stringify!($f) => Some(self.$f),)*
                    _ => None,
                }
            };
        }
        stat_fields!(g)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut f64> {
        macro_rules! g {
            ($($f:ident),*) => {
                match name {
                    $(stringify!($f) => Some(&mut self.$f),)*
                    _ => None,
                }
            };
        }
        stat_fields!(g)
    }

    /// A node's effect, `levels` times.
    pub fn apply(&mut self, n: &NodeSpec, levels: u32) {
        if levels == 0 {
            return;
        }
        for (k, v) in &n.mul {
            if let Some(s) = self.get_mut(k) {
                *s *= v.powi(levels as i32);
            }
        }
        for (k, v) in &n.add {
            if let Some(s) = self.get_mut(k) {
                *s += v * levels as f64;
            }
        }
        for (k, v) in &n.max_set {
            if let Some(s) = self.get_mut(k) {
                *s = s.max(*v);
            }
        }
    }

    /// The lottery's take off a run's time, as a rate multiplier (Benjamin, 31 Dec: "a
    /// placeholder lottery system that can cut a run by up to 25 percent when fully utilized").
    pub fn luck_mult(&self, l: &LotterySpec) -> f64 {
        let cut = l.max_cut * (1.0 - (-self.luck / l.k.max(1e-9)).exp());
        1.0 / (1.0 - cut)
    }
}

/// A body on offer (or the win body): what the model needs of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    pub class: String,
    pub radius_m: f64,
    /// kg per m2 of the slice.
    pub rho: f64,
    pub hard: f64,
    pub win: bool,
}

impl Body {
    /// Its mass (kg): a disc 1 m thick, as the game's.
    pub fn mass(&self) -> f64 {
        std::f64::consts::PI * self.radius_m * self.radius_m * self.rho
    }
}

/// A cheap, seedable random stream (the playthrough's own; nothing machine-dependent).
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03)
    }
    pub fn next_u64(&mut self) -> u64 {
        // splitmix64
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// 0..1
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn range(&mut self, r: [f64; 2]) -> f64 {
        r[0] + (r[1] - r[0]) * self.unit()
    }
    /// Log-uniform in the range.
    pub fn log_range(&mut self, r: [f64; 2]) -> f64 {
        (r[0].ln() + (r[1].ln() - r[0].ln()) * self.unit()).exp()
    }
}
