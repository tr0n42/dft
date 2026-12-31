//! One run on one body, in the fast model (the equations: data/progression.toml's head).
//!
//! The swarm (X, kg) mines (y_eff a second per kg), builds itself from what it mines with the
//! energy it makes (a fixed furnace plus THE HERD, which grows with it), up to what it can reach
//! of the body; a share of what it mines goes to research, whose levels (the run tree) multiply
//! its numbers for the rest of the run. The core comes when core_share of the body is mined.

use super::{Body, Progression, ResearchSpec, Stats};
use std::collections::BTreeSet;

/// How the run tree is researched: the in-run AI module's weights.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResearchMode {
    /// Every open branch alike: the player makes no choices in the run.
    Even,
    /// The branch that eases what binds the swarm now, cheapest first.
    Smart,
}

/// What binds the swarm at a moment (for the smart module and the statistics).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Bind {
    #[default]
    Energy,
    Reach,
    Mining,
}

#[derive(Debug, Clone, Default)]
pub struct RunResult {
    /// When the core came (game s), if it did.
    pub core_s: Option<f64>,
    /// The run's length (game s): to the core and the departure, or the limit.
    pub game_s: f64,
    pub mined: f64,
    /// Mass brought home (kg), after the pulse.
    pub home_kg: f64,
    /// Energy that went to research (E).
    pub research_e: f64,
    pub lost_kg: f64,
    /// Run-tree levels reached, by branch.
    pub levels: Vec<(String, u32)>,
    pub peak_x: f64,
    pub e_made: f64,
    /// Seconds spent bound by each of energy, reach and mining.
    pub bound_s: [f64; 3],
    pub steps: u32,
}

impl RunResult {
    pub fn levels_total(&self) -> u32 {
        self.levels.iter().map(|(_, n)| n).sum()
    }
}

/// The share of a disc of radius `r` within `d` of its edge (m2).
fn reach_area(r: f64, d: f64) -> f64 {
    let inner = (r - d).max(0.0);
    std::f64::consts::PI * (r * r - inner * inner)
}

/// The run tree's branches open in this run (their meta node owned).
pub fn open_branches<'a>(p: &'a Progression, owned: &BTreeSet<String>) -> Vec<&'a ResearchSpec> {
    p.research.iter().filter(|r| owned.contains(&r.needs)).collect()
}

/// Which stats a run-tree branch eases, by what binds (the smart module's reading).
fn eases(stat: &str, bind: Bind) -> f64 {
    match (stat, bind) {
        ("power" | "herd" | "e_kg", Bind::Energy) => 3.0,
        ("depth", Bind::Reach) => 3.0,
        ("y" | "hard", Bind::Mining) => 3.0,
        ("y" | "hard", _) => 1.5,
        ("loss", _) => 1.2,
        ("home", _) => 0.6,
        _ => 0.8,
    }
}

/// Play one run.
pub fn play(p: &Progression, base: &Stats, owned: &BTreeSet<String>, body: &Body, mode: ResearchMode) -> RunResult {
    let mut s = base.clone();
    let luck = s.luck_mult(&p.lottery);
    let class = p.class(&body.class);
    let missing = class.map_or(0, |c| c.needs.iter().filter(|k| !owned.contains(*k)).count());
    let gate = p.gate.y_penalty.powi(missing as i32);
    let gate_depth = p.gate.penalty.powi(missing as i32);
    let branches = open_branches(p, owned);
    let mut level = vec![0u32; branches.len()];
    let mut closed = vec![false; branches.len()];
    let mut pool = 0.0; // research energy waiting for its next level
    let body_kg = body.mass();
    let core_at = s.core_share.clamp(0.05, 1.0) * body_kg;

    let mut x = s.x0.max(1.0);
    let mut stock = s.seed;
    let mut e = s.cache;
    let mut mined = 0.0;
    let mut t = 0.0;
    let mut out = RunResult::default();
    let mut core_s = None;
    let mut bind = Bind::Energy;
    let dbg = std::env::var("DFT_PROGDBG").ok().and_then(|v| v.parse::<f64>().ok()).is_some_and(|r| body.radius_m >= r);
    while t < p.time.limit_s {
        let y_eff = s.y * luck * gate / (1.0 + (body.hard - 1.0).max(0.0) / s.hard.max(1e-6));
        let income = (s.power + s.herd * x) * luck;
        let cap_x = s.cover * reach_area(body.radius_m, (s.depth * gate_depth).max(1.0));
        let rate = y_eff * x;
        let left = (body_kg - mined).max(0.0);
        // The step: a small share of the fastest timescale, 1-30 s.
        let grow_scale = if x > 0.0 { x / (income / s.e_kg.max(1e-9) + 1e-9) } else { 1.0 };
        let mine_scale = (core_at - mined).max(1.0) / rate.max(1e-9);
        let dt = (0.05 * grow_scale.min(mine_scale)).clamp(1.0, 30.0).min(p.time.limit_s - t);
        t += dt;
        out.steps += 1;

        // Mining.
        let mine = (rate * dt).min(left);
        mined += mine;
        stock += mine;
        // Energy: research draws its share of what is made (as the game's: CUTTER UPGRADES and
        // DEEPER THOUGHT set it), the rest goes to the store.
        let to_research = if s.research > 0.0 && !branches.is_empty() && closed.iter().any(|c| !c) { s.research.min(0.9) * income * dt } else { 0.0 };
        e = (e + income * dt - to_research).min(s.cache + 300.0 * income);
        out.e_made += income * dt;

        // Research: levels bought from the energy drawn, into the branches the module picks.
        if to_research > 0.0 {
            pool += to_research;
            out.research_e += to_research;
            // What the rest of the run is likely to give it (for out of reach).
            let rest_s = (core_at - mined).max(0.0) / rate.max(1e-9);
            loop {
                // The next level: the open branches ranked by the module, `paths` of them shared.
                let mut cands: Vec<(usize, f64)> = (0..branches.len())
                    .filter(|&i| !closed[i])
                    .map(|i| {
                        let b = branches[i];
                        let cost = b.e * b.growth.powi(level[i] as i32);
                        let w = match mode {
                            ResearchMode::Even => 1.0 / cost,
                            ResearchMode::Smart => eases(&b.stat, bind) / cost,
                        };
                        (i, w)
                    })
                    .collect();
                if cands.is_empty() {
                    break;
                }
                cands.sort_by(|a, b| b.1.total_cmp(&a.1));
                cands.truncate(s.paths.max(1.0) as usize);
                // (Even: the cheapest of the paths first, so all rise together; smart: the best.)
                let i = cands[0].0;
                let b = branches[i];
                let cost = b.e * b.growth.powi(level[i] as i32);
                if pool < cost {
                    // Out of reach for this round (Benjamin, 23 Dec: "once it's out of reach, it's
                    // out of reach"): more than the rest of the run could pay for.
                    if cost > pool + s.research * income * rest_s {
                        closed[i] = true;
                        continue;
                    }
                    break;
                }
                pool -= cost;
                level[i] += 1;
                if let Some(v) = s.get_mut(&b.stat) {
                    *v *= b.per;
                }
            }
        }

        // Growth: what the store, the stockpile and the reach allow.
        let by_e = e / s.e_kg.max(1e-9);
        let room = (cap_x - x).max(0.0);
        let dx = by_e.min(stock).min(room);
        bind = if room <= dx + 1e-9 && room < by_e.min(stock) {
            Bind::Reach
        } else if by_e <= stock {
            Bind::Energy
        } else {
            Bind::Mining
        };
        out.bound_s[bind as usize] += dt;
        x += dx;
        stock -= dx;
        e -= dx * s.e_kg;
        let lost = x * (1.0 - (-s.loss * dt).exp());
        x -= lost;
        out.lost_kg += lost;
        out.peak_x = out.peak_x.max(x);

        if dbg && out.steps % 50 == 0 {
            eprintln!("progdbg r {:.0} t {:.0} x {:.3e} cap {:.3e} mined {:.3e}/{:.3e} income {:.3e} e {:.3e} y_eff {:.3} depth {:.0} bind {:?}", body.radius_m, t, x, cap_x, mined, core_at, income, e, y_eff, s.depth * gate_depth, bind);
        }
        if core_s.is_none() && mined >= core_at - 1e-6 {
            core_s = Some(t);
            break;
        }
    }
    out.core_s = core_s;
    out.game_s = core_s.map_or(t, |c| c + p.time.exit_s);
    out.mined = mined;
    let haul = (mined + s.seed - out.lost_kg).max(0.0);
    out.home_kg = haul.min(s.carry) * s.home.clamp(0.0, 1.0);
    out.levels = branches.iter().zip(&level).map(|(b, &n)| (b.name.clone(), n)).collect();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prog() -> Progression {
        Progression::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/progression.toml")).unwrap()
    }

    #[test]
    fn a_pebble_is_eaten_in_minutes() {
        let p = prog();
        let body = Body { class: "pebble".into(), radius_m: 46.0, rho: 3000.0, hard: 1.0, win: false };
        let r = play(&p, &p.base, &BTreeSet::new(), &body, ResearchMode::Even);
        let c = r.core_s.expect("core");
        assert!(c > 120.0 && c < 1200.0, "core at {c} s");
    }
}
