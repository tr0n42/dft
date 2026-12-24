//! tutsweep: play tutorial 0 headless under sets of economy changes and director orders, and say
//! for each how fast the core came out and what it wasted (Benjamin, 23 Dec 2026: "Try a series
//! of tests with various economy costs for each unit and director orders to find the sweet spot
//! between a ridiculous number of drones running out of work and things being too expensive to
//! produce en masse").
//!
//!   tutsweep --sets <file> [--jobs 12] [--limit-min 90] [--out out/tutsweep.csv] [--options a,b]
//!
//! The sets file: one set a line, `name | changes`, the changes as the master swarm's overlay
//! (src/master.rs apply_overlay), `;` between: `harvester.energy_cost *= 4`, `fleet.max_haulers =
//! 12`, `hauler.mass_cost += 1000`. Lines starting `#` are skipped. The tutorial's stored options
//! (data/scenarios/tutorial-0.toml) go under every set with --options.
//!
//! For each set: when the core came out, cutters built and at most alive, how the cutters spent
//! their time (out cutting, waiting at a hauler, in flocks with nothing left to cut), haulers built,
//! at most alive, idle and recycled, cargo ships at most, seconds browned out, and the haul.

use dft_sim::economy::Economy;
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::{Path, PathBuf};

fn arg(args: &[String], k: &str) -> Option<String> {
    args.iter().position(|a| a == k).and_then(|i| args.get(i + 1).cloned())
}

#[derive(Default, Clone)]
struct Out {
    core_min: Option<f64>,
    cutters_built: u64,
    cutters_peak: u64,
    cutters_mean: f64,
    out_share: f64,
    wait_share: f64,
    dry_share: f64,
    haulers_built: u64,
    haulers_peak: usize,
    haulers_idle_share: f64,
    haulers_recycled: u64,
    cargo_peak: usize,
    brownout_s: f64,
    haul_mt: f64,
    eaten: f64,
}

fn play(data: &Path, options: &[String], changes: &str, limit_min: f64) -> Result<Out, String> {
    let opts: Vec<&str> = options.iter().map(|s| s.as_str()).collect();
    let eco = Economy::load_scenario_over(&data.join("economy.toml").to_string_lossy(), &data.join("scenarios/tutorial-0.toml").to_string_lossy(), &opts, changes)?;
    let planet = dft_sim::load_body(data, "tutorial-0-1km")?;
    let mut s = Sim::new(World::new(planet), eco);
    let mut o = Out::default();
    let (mut n, mut cut_sum, mut idle_h, mut all_h) = (0u64, 0.0, 0.0, 0.0);
    let mut t = 0.0;
    while t < limit_min * 60.0 {
        t += 10.0;
        s.run(t);
        let alive = s.harvesters_alive();
        let hs: Vec<_> = s.haulers.iter().filter(|h| h.alive).collect();
        let idle = hs.iter().filter(|h| format!("{:?}", h.state) == "Idle").count();
        o.cutters_peak = o.cutters_peak.max(alive);
        o.haulers_peak = o.haulers_peak.max(hs.len());
        o.cargo_peak = o.cargo_peak.max(s.cargo_ships.len());
        n += 1;
        cut_sum += alive as f64;
        idle_h += idle as f64;
        all_h += hs.len() as f64;
        if let Some(h) = s.prize_view().and_then(|p| p.harvested_at) {
            o.core_min = Some(h / 60.0);
            break;
        }
    }
    o.cutters_built = s.harvesters_built;
    o.cutters_mean = cut_sum / n.max(1) as f64;
    let b = s.slot_busy();
    o.out_share = b.1 / b.0.max(1.0);
    o.wait_share = b.2 / b.0.max(1.0);
    o.dry_share = b.3 / b.0.max(1.0);
    o.haulers_built = s.haulers_built;
    o.haulers_idle_share = idle_h / all_h.max(1.0);
    o.haulers_recycled = s.fleet_books.recycled;
    o.brownout_s = s.brownout_ticks as f64 * s.eco.tick_s;
    o.haul_mt = s.mass / 1e9;
    o.eaten = s.consumed_share();
    Ok(o)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let sets_path = arg(&args, "--sets").expect("--sets <file>");
    let jobs: usize = arg(&args, "--jobs").and_then(|s| s.parse().ok()).unwrap_or(12);
    let limit: f64 = arg(&args, "--limit-min").and_then(|s| s.parse().ok()).unwrap_or(90.0);
    let out = PathBuf::from(arg(&args, "--out").unwrap_or("out/tutsweep.csv".into()));
    let options: Vec<String> = arg(&args, "--options").map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()).unwrap_or_default();
    let text = std::fs::read_to_string(&sets_path).unwrap();
    let sets: Vec<(String, String)> = text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| match l.split_once('|') {
            Some((a, b)) => (a.trim().to_string(), b.trim().to_string()),
            None => (l.to_string(), String::new()),
        })
        .collect();
    println!("{} sets on {jobs} threads (options {:?})", sets.len(), options);
    let todo = std::sync::Arc::new(std::sync::Mutex::new(sets.iter().cloned().enumerate().collect::<Vec<_>>()));
    let res = std::sync::Arc::new(std::sync::Mutex::new(Vec::<(usize, String, String, Result<Out, String>)>::new()));
    let mut hs = Vec::new();
    for _ in 0..jobs {
        let (todo, res, data, options) = (todo.clone(), res.clone(), data.clone(), options.clone());
        hs.push(std::thread::spawn(move || loop {
            let Some((i, (name, ch))) = todo.lock().unwrap().pop() else { break };
            let r = play(&data, &options, &ch, limit);
            match &r {
                Ok(o) => println!(
                    "{name:<28} core {:>6}  cutters {:>6} built {:>5} peak  out {:>3.0}% wait {:>3.0}% dry {:>3.0}%  haulers {:>4} built {:>3} peak {:>3.0}% idle {:>4} recycled  cargo {:>2}  brownout {:>5.0} s",
                    o.core_min.map_or("--".into(), |m| format!("{m:.1}")),
                    o.cutters_built,
                    o.cutters_peak,
                    o.out_share * 100.0,
                    o.wait_share * 100.0,
                    o.dry_share * 100.0,
                    o.haulers_built,
                    o.haulers_peak,
                    o.haulers_idle_share * 100.0,
                    o.haulers_recycled,
                    o.cargo_peak,
                    o.brownout_s
                ),
                Err(e) => println!("{name}: {e}"),
            }
            res.lock().unwrap().push((i, name, ch, r));
        }));
    }
    for h in hs {
        let _ = h.join();
    }
    let mut r = std::mem::take(&mut *res.lock().unwrap());
    r.sort_by_key(|x| x.0);
    let mut csv = String::from("set,changes,core_min,cutters_built,cutters_peak,cutters_mean,out_share,wait_share,dry_share,haulers_built,haulers_peak,haulers_idle_share,haulers_recycled,cargo_peak,brownout_s,haul_mt,eaten\n");
    for (_, name, ch, o) in &r {
        if let Ok(o) = o {
            csv += &format!(
                "{name},\"{ch}\",{},{},{},{:.0},{:.3},{:.3},{:.3},{},{},{:.3},{},{},{:.0},{:.3},{:.3}\n",
                o.core_min.map_or(String::new(), |m| format!("{m:.2}")),
                o.cutters_built,
                o.cutters_peak,
                o.cutters_mean,
                o.out_share,
                o.wait_share,
                o.dry_share,
                o.haulers_built,
                o.haulers_peak,
                o.haulers_idle_share,
                o.haulers_recycled,
                o.cargo_peak,
                o.brownout_s,
                o.haul_mt,
                o.eaten
            );
        }
    }
    if let Some(d) = out.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    std::fs::write(&out, csv).unwrap();
    println!("wrote {}", out.display());
}
