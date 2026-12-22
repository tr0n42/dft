//! The master swarm, between runs (Benjamin, 22 Dec 2026: "we will store the materials
//! collected and add it to our total swarm mass in the meta game. energy is just lost, presumed
//! consumed in the travel back"). A small ledger kept beside the saves (master-swarm.toml): the
//! swarm's mass from every run brought home, and each run's record, its core among them. The
//! meta tree will spend from it; the years of travel at the speed of light come later.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Master {
    /// All the mass brought home (kg).
    pub mass_kg: f64,
    /// Cores brought home, their worth in all (meta currency).
    pub core_value: f64,
    #[serde(default)]
    pub run: Vec<RunRecord>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RunRecord {
    pub body: String,
    pub seed: u64,
    /// What came home (kg), the core (its name and worth), the run's length (game s), the
    /// energy spent on the way home (E), and when it ended (seconds since 1970).
    pub haul_kg: f64,
    pub core: String,
    pub core_value: f64,
    pub game_s: f64,
    pub energy_lost: f64,
    pub ended: u64,
}

impl Master {
    pub fn load(path: &Path) -> Master {
        std::fs::read_to_string(path).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default()
    }

    /// A run brought home: its haul added, its record kept; written back.
    pub fn add(path: &Path, r: RunRecord) -> Result<Master, String> {
        let mut m = Master::load(path);
        m.mass_kg += r.haul_kg;
        m.core_value += r.core_value;
        m.run.push(r);
        let text = toml::to_string(&m).map_err(|e| e.to_string())?;
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        std::fs::write(path, format!("# The master swarm (dft-sim src/master.rs): what every run brought home.\n{text}")).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(m)
    }
}
