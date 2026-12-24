//! economy: play runs headless to the swarm's going and print each run's report, for the meta
//! tree's prices (Benjamin, 23 Dec 2026: "maybe run some tests to see what the economy is like";
//! docs/design/meta-tree.md). Plays tutorial 0, then bodies as the survey array offers them, each
//! with the starter swarm as the Forge has it at level 0, and writes what came home: the run's
//! length, the haul, the core (kind, mass, its worth today), the share eaten, the research done and
//! every element gathered.
//!
//!   economy [--runs 12] [--seed 12345] [--jobs 4] [--limit-min 150] [--brood 0] [--out out/economy]
//!
//! Writes <out>/runs.csv (one line a run) and <out>/elements.csv (kg of each element, a column a
//! run) and prints a summary.

use dft_sim::master::{Campaign, Master, RunReport};
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn arg(args: &[String], k: &str) -> Option<String> {
    args.iter().position(|a| a == k).and_then(|i| args.get(i + 1).cloned())
}

fn mins(s: f64) -> String {
    format!("{}:{:02}", (s / 60.0) as u64, (s % 60.0) as u64)
}

/// Run a sim until the swarm has gone (or the limit): its report, or None by the limit.
fn play_out(mut sim: Sim, limit_min: f64) -> Option<RunReport> {
    let mut m = 0.0;
    while m < limit_min {
        m += 1.0;
        sim.run(m * 60.0);
        if sim.launched_at.is_some() {
            return Some(sim.run_report());
        }
    }
    None
}

struct Job {
    label: String,
    kind: String,
    ly: f64,
    sim: Box<dyn FnOnce() -> Result<Sim, String> + Send>,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let camp = Campaign::load(&data).unwrap();
    let seed: u64 = arg(&args, "--seed").and_then(|s| s.parse().ok()).unwrap_or(12345);
    let runs: usize = arg(&args, "--runs").and_then(|s| s.parse().ok()).unwrap_or(12);
    let jobs: usize = arg(&args, "--jobs").and_then(|s| s.parse().ok()).unwrap_or(4);
    let limit: f64 = arg(&args, "--limit-min").and_then(|s| s.parse().ok()).unwrap_or(150.0);
    let brood: u32 = arg(&args, "--brood").and_then(|s| s.parse().ok()).unwrap_or(0);
    let out = PathBuf::from(arg(&args, "--out").unwrap_or("out/economy".into()));
    let _ = std::fs::create_dir_all(&out);

    let mut m = Master::new(seed, &camp);
    if brood > 0 {
        m.levels.insert("brood".into(), brood);
    }
    let meta = m.economy_overlay(&camp);
    let economy: Vec<(String, String)> = if meta.is_empty() { vec![] } else { vec![("meta".to_string(), meta.clone())] };

    let mut todo: Vec<Job> = Vec::new();
    {
        let data = data.clone();
        todo.push(Job {
            label: "tutorial-0".into(),
            kind: "Tutorial 0".into(),
            ly: camp.first_ly,
            sim: Box::new(move || {
                let planet = dft_sim::load_body(&data, "tutorial-0-1km")?;
                let eco = dft_sim::economy::Economy::load_scenario(&data.join("economy.toml").to_string_lossy(), &data.join("scenarios/tutorial-0.toml").to_string_lossy(), &[]).map_err(|e| e.to_string())?;
                Ok(Sim::new(World::new(planet), eco))
            }),
        });
    }
    for i in 0..runs.saturating_sub(1) {
        let t = dft_sim::targets::draw_any(&camp, seed, i);
        let text = dft_sim::targets::body_text(&camp, &t).unwrap();
        let src = dft_sim::replay::BodySource { name: t.name.clone(), text, seed: t.seed, glamour: 0.4, economy: economy.clone() };
        let data = data.clone();
        todo.push(Job {
            label: format!("{} r{:.0}", t.name, t.radius_m),
            kind: t.kind.clone(),
            ly: t.ly,
            sim: Box::new(move || {
                let (planet, eco) = dft_sim::replay::build_planet(&data, &src)?;
                Ok(Sim::new(World::new(planet), eco))
            }),
        });
    }
    let n = todo.len();
    println!("{n} runs on {jobs} threads, up to {limit:.0} game minutes each (Brood seed level {brood})");
    let todo = std::sync::Arc::new(std::sync::Mutex::new(todo.into_iter().enumerate().collect::<Vec<_>>()));
    let results = std::sync::Arc::new(std::sync::Mutex::new(Vec::<(usize, String, String, f64, Option<RunReport>)>::new()));
    let mut hs = Vec::new();
    for _ in 0..jobs {
        let (todo, results) = (todo.clone(), results.clone());
        hs.push(std::thread::spawn(move || loop {
            let Some((i, job)) = todo.lock().unwrap().pop() else { break };
            let start = std::time::Instant::now();
            let r = match (job.sim)() {
                Ok(sim) => play_out(sim, limit),
                Err(e) => {
                    println!("#{i} {}: {e}", job.label);
                    None
                }
            };
            match &r {
                Some(r) => println!(
                    "#{i} {:<22} {:<14} core {} at {}, gone {}, haul {:.2} Mt, core {:.0} t worth {:.2}, eaten {:.0}%, cutters {} (peak {}), haulers {}, cargo ships {} peak ({:.0} s)",
                    job.label,
                    job.kind,
                    r.core,
                    mins(r.core_s),
                    mins(r.game_s),
                    r.haul_kg / 1e9,
                    r.core_kg / 1e3,
                    r.core_value,
                    r.eaten * 100.0,
                    r.cutters_built,
                    r.peak_cutters,
                    r.haulers_built,
                    r.peak_cargo,
                    start.elapsed().as_secs_f64()
                ),
                None => println!("#{i} {} {}: not gone by {limit:.0} min ({:.0} s)", job.label, job.kind, start.elapsed().as_secs_f64()),
            }
            results.lock().unwrap().push((i, job.label, job.kind, job.ly, r));
        }));
    }
    for h in hs {
        let _ = h.join();
    }
    let mut res = std::mem::take(&mut *results.lock().unwrap());
    res.sort_by_key(|r| r.0);

    // runs.csv
    let mut csv = String::from("label,kind,ly,core,core_tier,core_s,game_s,haul_kg,bonus_kg,core_kg,core_value,eaten,cutters_built,peak_cutters,research_kg,research_e,research_done,energy_made,brownout_s\n");
    for (_, label, kind, ly, r) in &res {
        if let Some(r) = r {
            let done: u32 = r.research.values().sum();
            csv += &format!(
                "{label},{kind},{ly:.2},{},{},{:.0},{:.0},{:.0},{:.0},{:.0},{:.3},{:.4},{},{},{:.0},{:.0},{done},{:.0},{:.0}\n",
                r.core, r.core_tier, r.core_s, r.game_s, r.haul_kg, r.bonus_kg, r.core_kg, r.core_value, r.eaten, r.cutters_built, r.peak_cutters, r.research_kg, r.research_e, r.energy_made, r.brownout_s
            );
        } else {
            csv += &format!("{label},{kind},{ly:.2},,,,,,,,,,,,,,,,\n");
        }
    }
    std::fs::write(out.join("runs.csv"), csv).unwrap();

    // elements.csv: kg of each element, a column a run.
    let done: Vec<&(usize, String, String, f64, Option<RunReport>)> = res.iter().filter(|r| r.4.is_some()).collect();
    let mut all: BTreeMap<String, f64> = BTreeMap::new();
    for r in &done {
        for (e, kg) in &r.4.as_ref().unwrap().elements {
            *all.entry(e.clone()).or_default() += kg;
        }
    }
    let mut order: Vec<(&String, &f64)> = all.iter().collect();
    order.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());
    let mut ecsv = String::from("element,total_kg");
    for r in &done {
        ecsv += &format!(",{}", r.1);
    }
    ecsv += "\n";
    for (e, tot) in &order {
        ecsv += &format!("{e},{tot:.0}");
        for r in &done {
            ecsv += &format!(",{:.0}", r.4.as_ref().unwrap().elements.get(*e).copied().unwrap_or(0.0));
        }
        ecsv += "\n";
    }
    std::fs::write(out.join("elements.csv"), ecsv).unwrap();

    // Summary.
    let k = done.len().max(1) as f64;
    let rep = |f: &dyn Fn(&RunReport) -> f64| -> (f64, f64, f64) {
        let mut v: Vec<f64> = done.iter().map(|r| f(r.4.as_ref().unwrap())).collect();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        if v.is_empty() {
            return (0.0, 0.0, 0.0);
        }
        (v[0], v[v.len() / 2], v[v.len() - 1])
    };
    println!("\n{} of {n} runs finished", done.len());
    let p = |name: &str, (a, b, c): (f64, f64, f64), unit: &str| println!("  {name:<26} min {a:>10.2}  median {b:>10.2}  max {c:>10.2} {unit}");
    p("run to core (min)", rep(&|r| r.core_s / 60.0), "");
    p("run to gone (min)", rep(&|r| r.game_s / 60.0), "");
    p("haul (Mt)", rep(&|r| r.haul_kg / 1e9), "");
    p("core mass (t)", rep(&|r| r.core_kg / 1e3), "");
    p("core worth (today's units)", rep(&|r| r.core_value), "");
    p("share eaten (%)", rep(&|r| r.eaten * 100.0), "");
    p("research done (upgrades)", rep(&|r| r.research.values().sum::<u32>() as f64), "");
    p("haul per game minute (kt)", rep(&|r| r.haul_kg / 1e6 / (r.game_s / 60.0)), "");
    let tot: f64 = all.values().sum();
    println!("\n  elements over all {} runs ({:.2} Mt gathered; mean a run {:.2} Mt):", done.len(), tot / 1e9, tot / 1e9 / k);
    for (e, kg) in order.iter().take(30) {
        println!("    {e:<3} {:>10.1} kt total  {:>8.1} kt a run  {:>6.3}%", **kg / 1e6, **kg / 1e6 / k, **kg / tot * 100.0);
    }
    let rare: Vec<String> = order.iter().skip(30).map(|(e, kg)| format!("{e} {:.0} kg", **kg / k)).collect();
    println!("    the rest, a run: {}", rare.join(", "));
    println!("\nwrote {} and {}", out.join("runs.csv").display(), out.join("elements.csv").display());
}
