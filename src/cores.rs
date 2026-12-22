//! Planet cores: the prize at the middle of a body (Benjamin, 22 Dec 2026: "The end goal is
//! to harvest the small core which will act as a meta currency. Cores need to be created and
//! procedural, named after increasingly valuable materials. This one would be the least
//! valuable - the iron core.").
//!
//! The ladder of kinds is data/cores.toml. A body asks for one with `[core]` in its spec (a
//! rung by number or by name, and a radius); its seed varies the radius and the purity, and
//! the core's value is its mass times its rung's value a tonne times its purity. The core is
//! a disc at the body's middle: harvested when no solid cell is left inside it.

use serde::Deserialize;

/// What a body's spec asks for.
#[derive(Debug, Clone, Deserialize)]
pub struct CoreSpec {
    /// A rung of the ladder by number (0, the least valuable: iron).
    #[serde(default)]
    pub tier: Option<usize>,
    /// Or by name ("Iron").
    #[serde(default)]
    pub kind: Option<String>,
    /// Its radius (m), before the seed's variation.
    pub radius_m: f64,
    /// How far the seed may move the radius, a share either way.
    #[serde(default = "vary")]
    pub vary: f64,
}

fn vary() -> f64 {
    0.15
}

/// A rung of the ladder.
#[derive(Debug, Clone, Deserialize)]
pub struct Kind {
    pub name: String,
    pub material: String,
    pub inclusion: String,
    pub value_per_t: f64,
}

#[derive(Deserialize)]
struct Ladder {
    kind: Vec<Kind>,
}

/// The ladder, least valuable first (data/cores.toml, built in).
pub fn ladder() -> &'static [Kind] {
    static L: std::sync::OnceLock<Vec<Kind>> = std::sync::OnceLock::new();
    L.get_or_init(|| toml::from_str::<Ladder>(include_str!("../data/cores.toml")).expect("data/cores.toml").kind)
}

/// A body's core, made from its spec and seed.
#[derive(Debug, Clone, PartialEq)]
pub struct Core {
    /// Its rung (0: iron).
    pub tier: usize,
    /// "Iron core".
    pub name: String,
    pub material: String,
    pub inclusion: String,
    pub radius_m: f64,
    /// The share of its cells that are its own material (the rest its inclusion).
    pub purity: f64,
    /// Meta currency per tonne of it at full purity.
    pub value_per_t: f64,
}

impl Core {
    /// The core a spec asks for, varied by the body's seed.
    pub fn generate(spec: &CoreSpec, seed: u64) -> Result<Core, String> {
        let l = ladder();
        let tier = match (&spec.kind, spec.tier) {
            (Some(k), _) => l.iter().position(|x| x.name.eq_ignore_ascii_case(k)).ok_or_else(|| format!("no core kind \"{k}\" in data/cores.toml"))?,
            (None, Some(t)) => t.min(l.len() - 1),
            (None, None) => 0,
        };
        let k = &l[tier];
        let u = |salt: u64| (crate::noise::hash(seed, salt as i64, 0, 0xC0DE) >> 11) as f64 / (1u64 << 53) as f64;
        let radius_m = (spec.radius_m * (1.0 + spec.vary * (2.0 * u(1) - 1.0))).max(1.0);
        let purity = 0.86 + 0.13 * u(2);
        Ok(Core { tier, name: format!("{} core", k.name), material: k.material.clone(), inclusion: k.inclusion.clone(), radius_m, purity, value_per_t: k.value_per_t })
    }

    /// Whether cell (x, y) is its own material (else its inclusion): seeded per cell.
    pub fn pure_at(&self, seed: u64, x: i64, y: i64) -> bool {
        ((crate::noise::hash(seed, x, y, 0xC07E) >> 11) as f64 / (1u64 << 53) as f64) < self.purity
    }

    /// Whether cell (x, y) lies inside it.
    pub fn holds(&self, x: i64, y: i64) -> bool {
        let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
        fx * fx + fy * fy < self.radius_m * self.radius_m
    }

    /// Its cells, as a list (a disc at the middle).
    pub fn cells(&self) -> Vec<(i64, i64)> {
        let n = self.radius_m.ceil() as i64;
        let mut v = Vec::new();
        for y in -n..n {
            for x in -n..n {
                if self.holds(x, y) {
                    v.push((x, y));
                }
            }
        }
        v
    }
}
