//! tutorial: play a tutorial's scenarios headless and say how each went (Benjamin, 22 Dec 2026:
//! "present me with a series of scenarios in which you win this and what levers and paradigms
//! you'd employ"). A scenario file (data/scenarios/*.toml) holds the tutorial's economy, its
//! stored options and its scenarios (each a set of options); this plays each scenario until the
//! core is harvested (or the limit), and reports when, the swarm minute by minute, and the
//! research done in each branch.
//!
//! Usage: tutorial [--file data/scenarios/tutorial-0.toml] [--all | --scenario NAME | --options a,b]
//!                 [--seeds 1] [--limit-min 90] [--minutes] [--out out]

use dft_sim::economy::Economy;
use dft_sim::planet::Planet;
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

fn mins(s: f64) -> String {
    format!("{}:{:02}", (s / 60.0) as u64, (s % 60.0) as u64)
}

#[derive(serde::Deserialize)]
struct File {
    name: String,
    body: String,
    target_min: f64,
    #[serde(default)]
    scenario: Vec<Scenario>,
}

#[derive(serde::Deserialize, Clone)]
struct Scenario {
    name: String,
    options: Vec<String>,
}

struct Outcome {
    core: Option<f64>,
    eaten: f64,
    peak_cutters: u64,
    peak_haulers: usize,
    research: Vec<(f64, String)>,
    done_per: Vec<usize>,
    furnace_e: f64,
    research_spent: (f64, f64),
    exit: dft_sim::swarm::ExitView,
    launched: Option<f64>,
    brownout_s: f64,
    cargo_ships: usize,
    timeline: Vec<String>,
    wall: f64,
}

type Plan = Vec<dft_sim::economy::ResearchStep>;

fn play(data: &Path, file: &Path, body: &str, options: &[String], seed_off: u64, limit_min: f64) -> Result<Outcome, String> {
    play_plan(data, file, body, options, None, seed_off, limit_min)
}

fn play_plan(data: &Path, file: &Path, body: &str, options: &[String], plan: Option<&Plan>, seed_off: u64, limit_min: f64) -> Result<Outcome, String> {
    let t = std::time::Instant::now();
    let opts: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
    let mut eco = Economy::load_scenario(&data.join("economy.toml").to_string_lossy(), &file.to_string_lossy(), &opts)?;
    if let Some(p) = plan {
        eco.research.plan = p.clone();
    }
    let p = dft_sim::load_body(data, body)?;
    let mut spec = p.spec.clone();
    spec.seed += seed_off;
    let planet = Planet::new(spec, p.mats.clone())?;
    let mut sim = Sim::new(World::new(planet), eco);
    let (mut peak_cutters, mut peak_haulers) = (0u64, 0usize);
    let mut timeline = Vec::new();
    let mut m = 0.0;
    let mut seen = std::collections::HashSet::new();
    while sim.launched_at.is_none() && m < limit_min {
        m += 1.0;
        sim.run(m * 60.0);
        if std::env::var_os("TUT_DBG").is_some() {
            let els = &sim.world.planet.mats.elements;
            let tot: f64 = sim.stock.kg.iter().sum();
            let r = &sim.eco.recipe;
            let (mut s2, mut p2) = (sim.stock.clone(), sim.parts.clone());
            let h = p2.build(&mut s2, els, r, &r.hauler).is_some();
            let (mut s3, mut p3) = (sim.stock.clone(), sim.parts.clone());
            let c = p3.build(&mut s3, els, r, &r.harvester).is_some();
            let have: Vec<String> = els.list.iter().enumerate().filter(|(i, _)| sim.stock.kg[*i] > 1.0).map(|(i, e)| format!("{} {:.0}", e.symbol, sim.stock.kg[i])).collect();
            let oi = els.index("O").unwrap();
            let bk: f64 = sim.fuel_bunker.iter().sum();
            let bunk: Vec<String> = els.list.iter().enumerate().filter(|(i, _)| sim.fuel_bunker.get(*i).copied().unwrap_or(0.0) > 1.0).map(|(i, e)| format!("{} {:.0}", e.symbol, sim.fuel_bunker[i])).collect();
            eprintln!("t {:.0}: furnace draw {:.2} el {} burnt {:.0} kg; bunker {bk:.0} kg (O {:.0}): {}", sim.time(), sim.furnace.draw, sim.furnace.el, sim.furnace.burnt_kg, sim.fuel_bunker.get(oi).copied().unwrap_or(0.0), bunk.join(" "));
            eprintln!("t {:.0}: burned {} crushed {} explosions {} deaths {} built {}", sim.time(), sim.burned, sim.crushed, sim.explosions, sim.deaths, sim.harvesters_built); eprintln!("t {:.0}: x deaths {} built {} slots {} packet {} spent rate {:?} made {:?}", sim.time(), sim.deaths, sim.harvesters_built, sim.slot_count(), sim.packet, sim.grid.spent_rate.map(|x| x.round()), sim.grid.made_rate.map(|x| x.round()));
            eprintln!("t {:.0}: stock {tot:.0} kg, mass {:.0}, hauler buildable {h}, cutter buildable {c}, parts {:?}; {}", sim.time(), sim.mass, sim.parts.n, have.join(" "));
        }
        let cutters = sim.harvesters_alive();
        let haulers = sim.haulers.iter().filter(|h| h.alive).count();
        peak_cutters = peak_cutters.max(cutters);
        peak_haulers = peak_haulers.max(haulers);
        let g = &sim.grid;
        let core = sim.prize_view().map_or(String::new(), |p| format!("core {}/{}", p.left, p.total));
        let made: f64 = g.made_rate.iter().sum();
        let rs: Vec<String> = sim.research_view().iter().map(|b| format!("{}", b.done)).collect();
        let log: Vec<String> = sim.director_log.iter().filter(|l| !seen.contains(*l)).cloned().collect();
        for l in &log {
            seen.insert(l.clone());
        }
        timeline.push(format!(
            "  {:>3} min  cutters {:>4}  haulers {:>2}  eaten {:>4.1}%  held {:>6.1} t / {:>6.1} t  energy {:>6.0} / {:>6.0}  made {:>5.1} E/s  research {}  {core}",
            m as u64,
            cutters,
            haulers,
            sim.consumed_share() * 100.0,
            sim.mass / 1000.0,
            sim.storage_cap().min(1e12) / 1000.0,
            sim.energy,
            g.cap,
            made,
            rs.join("/")
        ));
        for l in log {
            timeline.push(format!("            | {l}"));
        }
    }
    let research = sim.research.done.iter().map(|&(t, b, l, n)| (t, sim.research_done_name(b, l, n))).collect();
    let done_per: Vec<usize> = sim.research.at.iter().map(|a| a.iter().sum()).collect();
    Ok(Outcome {
        core: sim.prize_view().and_then(|p| p.harvested_at),
        eaten: sim.consumed_share(),
        peak_cutters,
        peak_haulers,
        research,
        done_per,
        furnace_e: sim.furnace.made_e,
        research_spent: sim.research.spent,
        exit: sim.exit_view(),
        launched: sim.launched_at,
        brownout_s: sim.brownout_ticks as f64 * sim.eco.tick_s,
        cargo_ships: sim.cargo_ships.len(),
        timeline,
        wall: t.elapsed().as_secs_f64(),
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut file, mut data, mut out) = (PathBuf::from("data/scenarios/tutorial-0.toml"), PathBuf::from("data"), PathBuf::from("out"));
    let (mut all, mut pick, mut options, mut seeds, mut limit, mut minutes) = (false, None::<String>, None::<Vec<String>>, 1u64, 90.0, false);
    let mut search = false;
    let mut i = 0;
    while i < args.len() {
        let v = args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--file" => (file, i) = (PathBuf::from(v), i + 1),
            "--data" => (data, i) = (PathBuf::from(v), i + 1),
            "--out" => (out, i) = (PathBuf::from(v), i + 1),
            "--all" => all = true,
            "--scenario" => (pick, i) = (Some(v), i + 1),
            "--options" => (options, i) = (Some(v.split(',').filter(|s| !s.is_empty()).map(String::from).collect()), i + 1),
            "--seeds" => (seeds, i) = (v.parse().unwrap_or(1), i + 1),
            "--limit-min" => (limit, i) = (v.parse().unwrap_or(90.0), i + 1),
            "--minutes" => minutes = true,
            "--search" => search = true,
            a => panic!("unknown argument {a}"),
        }
        i += 1;
    }
    let f: File = toml::from_str(&std::fs::read_to_string(&file).expect("scenario file")).expect("scenario file");
    if search {
        run_search(&data, &file, &f, options.clone().unwrap_or_default(), seeds, limit);
        return;
    }
    let mut list: Vec<Scenario> = match (options, pick) {
        (Some(o), _) => vec![Scenario { name: format!("options {}", o.join(",")), options: o }],
        (None, Some(n)) => f.scenario.iter().filter(|s| s.name.eq_ignore_ascii_case(&n)).cloned().collect(),
        (None, None) => {
            if all {
                f.scenario.clone()
            } else {
                f.scenario.iter().take(1).cloned().collect()
            }
        }
    };
    if list.is_empty() {
        list = f.scenario.clone();
    }
    let mut rep = String::new();
    writeln!(rep, "{} on {} (target {} min), {} seed(s), limit {} min\n", f.name, f.body, f.target_min, seeds, limit).unwrap();
    for s in &list {
        writeln!(rep, "== {} [{}]", s.name, s.options.join(", ")).unwrap();
        let mut times = Vec::new();
        for k in 0..seeds {
            match play(&data, &file, &f.body, &s.options, k, limit) {
                Err(e) => writeln!(rep, "  error: {e}").unwrap(),
                Ok(o) => {
                    times.push(o.core);
                    writeln!(
                        rep,
                        "  seed +{k}: core {}  eaten {:.0}%  peak {} cutters, {} haulers  cargo ships {}  furnace made {:.0} E  research spent {:.1} t, {:.0} E  brownout {:.0} s  research done {:?}  ({:.1} s)",
                        o.core.map(mins).unwrap_or_else(|| "NOT HARVESTED".into()),
                        o.eaten * 100.0,
                        o.peak_cutters,
                        o.peak_haulers,
                        o.cargo_ships,
                        o.furnace_e,
                        o.research_spent.0 / 1000.0,
                        o.research_spent.1,
                        o.brownout_s,
                        o.done_per,
                        o.wall
                    )
                    .unwrap();
                    writeln!(rep, "      exit: phase {}, recovered {:.1} t, haul {:.1} t, energy lost {:.0} E, gone at {}", o.exit.phase, o.exit.recovered_kg / 1000.0, o.exit.haul_kg / 1000.0, o.exit.energy_lost, o.launched.map(mins).unwrap_or_else(|| "-".into())).unwrap();
                    if k == 0 {
                        for (t, r) in &o.research {
                            writeln!(rep, "      {} {r}", mins(*t)).unwrap();
                        }
                        if minutes {
                            for l in &o.timeline {
                                writeln!(rep, "{l}").unwrap();
                            }
                        }
                    }
                }
            }
            print!("{rep}");
            rep.clear();
        }
        let got: Vec<f64> = times.iter().flatten().copied().collect();
        if !got.is_empty() {
            let mean = got.iter().sum::<f64>() / got.len() as f64;
            writeln!(rep, "  => core harvested in {} of {} runs, mean {}\n", got.len(), times.len(), mins(mean)).unwrap();
        } else {
            writeln!(rep, "  => core not harvested\n").unwrap();
        }
        print!("{rep}");
        rep.clear();
    }
    let _ = std::fs::create_dir_all(&out);
}

/// Every static weighting of the branches (each 0, 1 or 3), then two-phase plans built from the
/// best of those (switching at 6, 10 or 14 min), each on `seeds` seeds: the plans ranked by
/// their mean time to the core (a run that misses counts as the limit).
fn run_search(data: &Path, file: &Path, f: &File, options: Vec<String>, seeds: u64, limit: f64) {
    let eco = Economy::load_scenario(&data.join("economy.toml").to_string_lossy(), &file.to_string_lossy(), &options.iter().map(|s| s.as_str()).collect::<Vec<_>>()).expect("economy");
    let names: Vec<String> = eco.research.branch.iter().map(|b| b.name.clone()).collect();
    let step = |at: f64, w: &[f64]| dft_sim::economy::ResearchStep { at_min: at, weights: names.iter().cloned().zip(w.iter().copied()).collect() };
    let score = |plan: &Plan| -> (f64, Vec<f64>) {
        let ts: Vec<f64> = (0..seeds).map(|k| play_plan(data, file, &f.body, &options, Some(plan), k, limit).ok().and_then(|o| o.core).map(|t| t / 60.0).unwrap_or(limit)).collect();
        (ts.iter().sum::<f64>() / ts.len() as f64, ts)
    };
    let show = |w: &[f64]| names.iter().zip(w).map(|(n, v)| format!("{n} {v}")).collect::<Vec<_>>().join(", ");
    let levels = [0.0, 1.0, 3.0];
    let mut statics: Vec<(f64, Vec<f64>, Vec<f64>)> = Vec::new();
    let n = names.len();
    let total = levels.len().pow(n as u32);
    for code in 0..total {
        let w: Vec<f64> = (0..n).map(|i| levels[(code / levels.len().pow(i as u32)) % levels.len()]).collect();
        if w.iter().all(|&x| x == 0.0) && code != 0 {
            continue;
        }
        let (m, ts) = score(&vec![step(0.0, &w)]);
        statics.push((m, w, ts));
    }
    statics.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("{} on {}: static weights, best first (mean minutes to the core over {seeds} seeds)", f.name, f.body);
    for (m, w, ts) in statics.iter().take(12) {
        println!("  {m:>6.2}  [{}]  {:?}", show(w), ts.iter().map(|t| (t * 10.0).round() / 10.0).collect::<Vec<_>>());
    }
    println!("  ... worst:");
    for (m, w, _) in statics.iter().rev().take(4) {
        println!("  {m:>6.2}  [{}]", show(w));
    }
    // Two phases: each of the best 6 first, each of the best 6 after, at three switch times.
    let top: Vec<Vec<f64>> = statics.iter().take(6).map(|s| s.1.clone()).collect();
    let firsts: Vec<Vec<f64>> = top.iter().cloned().chain((0..n).map(|i| (0..n).map(|j| if i == j { 1.0 } else { 0.0 }).collect())).collect();
    let mut phased: Vec<(f64, String, Vec<f64>)> = Vec::new();
    for a in &firsts {
        for b in &top {
            if a == b {
                continue;
            }
            for at in [6.0, 10.0, 14.0] {
                let (m, ts) = score(&vec![step(0.0, a), step(at, b)]);
                phased.push((m, format!("[{}] then from {at} min [{}]", show(a), show(b)), ts));
            }
        }
    }
    phased.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("two-phase plans, best first:");
    for (m, d, ts) in phased.iter().take(10) {
        println!("  {m:>6.2}  {d}  {:?}", ts.iter().map(|t| (t * 10.0).round() / 10.0).collect::<Vec<_>>());
    }
}
