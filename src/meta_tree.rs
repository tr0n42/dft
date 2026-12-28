//! The swarm's ideas: every upgrade talked about, sorted into the meta tree, the run tree and the
//! lottery (data/meta-tree.toml; docs/design/meta-tree.md). Read by the Stellar Forge's page of
//! thought bubbles (game/src/ideas.rs). Nothing here is bought yet: it is the overview to settle
//! them one by one (Benjamin, 23 Dec 2026).
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Node {
    pub id: String,
    pub name: String,
    /// "meta", "run" or "lottery".
    #[serde(default)]
    pub tree: String,
    /// SWARM, MACHINES, WEAPONS, POWER, MATTER, VOYAGE or KNOWLEDGE.
    #[serde(default)]
    pub branch: String,
    /// Where along the journey it does the most (1 the first meals near home .. 6 the endgame).
    #[serde(default = "one")]
    pub stage: u32,
    #[serde(default)]
    pub after: Vec<String>,
    /// "built", "partly", "approved" (by Benjamin, not built) or "idea".
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub blurb: String,
    #[serde(default)]
    pub source: String,
}

fn one() -> u32 {
    1
}

#[derive(Deserialize)]
struct File {
    #[serde(default)]
    node: Vec<Node>,
}

/// The ideas in a file of that form.
pub fn load(path: &std::path::Path) -> Result<Vec<Node>, String> {
    let t = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    toml::from_str::<File>(&t).map(|f| f.node).map_err(|e| e.to_string())
}
