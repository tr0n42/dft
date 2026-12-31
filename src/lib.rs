//! The Dark Forest Theory: simulation core.
//!
//! M1: the planet generator (data-driven materials and body specs, a deterministic
//! `material(x, y)` for any 1 m cell, quadtree totals, previews).
//! M2: the world store (sparse changes over the generator), mining, the ledger,
//! compressed saves and determinism hashes.
//! M3: the swarm and the asteroid loop (drones, Mass and Energy, upgrades, launch).

/// Whether an environment switch is set, read once for each place that asks
/// (a launch-time switch never changes while the program runs; asked afresh
/// each time, on Windows each lookup allocates and takes a process-wide
/// lock, and some were asked per tick, per cell or per pixel: the code
/// review of 14 Dec 2026).
#[macro_export]
macro_rules! flag {
    ($name:literal) => {{
        static F: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *F.get_or_init(|| std::env::var_os($name).is_some())
    }};
}

/// An environment switch's text, read once for each place that asks.
#[macro_export]
macro_rules! flag_text {
    ($name:literal) => {{
        static F: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
        F.get_or_init(|| std::env::var($name).ok()).as_deref()
    }};
}

pub mod bodies;
pub mod cells;
pub mod cores;
pub mod charge;
pub mod deep;
pub mod dueq;
pub mod economy;
pub mod energy;
pub mod elements;
pub mod flora;
pub mod life;
pub mod flow;
pub mod eikonal;
pub mod flock_flow;
pub mod fuser;
pub mod recipes;
pub mod geology;
pub mod glamour;
pub mod ledger;
pub mod master;
pub mod targets;
pub mod meta_tree;
pub mod materials;
pub mod metal;
pub mod noise;
pub mod palette;
pub mod planet;
pub mod pour;
pub mod production;
pub mod progression;
pub mod reference;
pub mod relief;
pub mod render;
pub mod replay;
pub mod sandbox;
pub mod save;
pub mod spec;
pub mod specialty;
pub mod swarm;
pub mod texture;
pub mod totals;
pub mod spectacle;
pub mod tune;
pub mod world;

use std::path::Path;

/// Set how many threads the simulation's parallel work uses: two thirds of
/// the machine's (at least 2), leaving the rest for drawing and the system.
/// Call once, before anything runs in parallel. Results are the same on any
/// number of threads. Returns the number chosen.
pub fn use_sim_threads() -> usize {
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(6);
    let k = (n * 2 / 3).max(2);
    let _ = rayon::ThreadPoolBuilder::new().num_threads(k).thread_name(|i| format!("sim-{i}")).build_global();
    rayon::current_num_threads()
}

/// Load the material table and one body spec from a data folder.
pub fn load_body(data_dir: &Path, body: &str) -> Result<planet::Planet, String> {
    let mats = materials::MaterialTable::load(&data_dir.join("materials.toml").to_string_lossy())?;
    let spec = spec::BodySpec::load(&data_dir.join("bodies").join(format!("{body}.toml")).to_string_lossy())?;
    planet::Planet::new(spec, mats)
}
