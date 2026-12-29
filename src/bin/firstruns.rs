//! The first runs (Benjamin, 29 Dec 2026): "you should be able to play through the first couple
//! levels (all procgen) without any upgrades whatsoever. Do a few runs across 100 or so bodies with
//! only non-upgraded cutters going directly to the swarm and let me know how much material you
//! harvested, how much energy generated and consumed, how many parts built, how many cutters built,
//! and how long it took."
//!
//! Plays pebbles (data/campaign.toml `[pebble]`, src/targets.rs `pebble`) on their own scenario
//! (data/scenarios/pebble.toml: cutters only, flying home, no upgrades) to the core harvested and
//! the swarm's launch, and writes one row a body to out/firstruns/runs.csv, with a summary a rung.
//!
//!   cargo run --release --bin firstruns -- [--levels 3] [--per 34] [--seed 1] [--jobs 2]
//!     [--limit-min 60] [--out out/firstruns] [--minutes] [--only <level>:<i>]

use dft_sim::master::{Campaign, Target};
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::{Path, PathBuf};

#[derive(Clone, Default)]
struct Row {
    level: usize,
    i: usize,
    name: String,
    kind: String,
    radius_m: f64,
    core: String,
    core_r: f64,
    body_kg: f64,
    core_s: Option<f64>,
    launch_s: Option<f64>,
    end_s: f64,
    eaten: f64,
    mined_kg: f64,
    delivered_kg: f64,
    credited_kg: f64,
    fuel_kg: f64,
    held_kg: f64,
    e_start: f64,
    e_end: f64,
    e_min: f64,
    e_made_cargo: f64,
    e_made_other: f64,
    e_spent_upkeep: f64,
    e_spent_cutters: f64,
    e_spent_parts: f64,
    e_spent_other: f64,
    e_short: f64,
    brownout_s: f64,
    parts: u64,
    parts_kg: f64,
    cutters_built: u64,
    cutters_paid: u64,
    cutters_start: u64,
    cutters_peak: u64,
    cutters_lost: u64,
    cutters_worn: u64,
    cutters_burned: u64,
    cutters_crushed: u64,
    haulers: u64,
    mother_m: f64,
    mother_share: f64,
    wall_s: f64,
}

fn arg<T: std::str::FromStr>(args: &[String], k: &str, d: T) -> T {
    args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).and_then(|v| v.parse().ok()).unwrap_or(d)
}

fn mins(s: f64) -> String {
    format!("{}:{:02}", (s / 60.0) as u64, (s % 60.0) as u64)
}

fn play(data: &Path, camp: &Campaign, level: usize, i: usize, t: &Target, limit_min: f64, minutes: bool) -> Result<Row, String> {
    let wall = std::time::Instant::now();
    let text = dft_sim::targets::body_text(camp, t)?;
    let src = dft_sim::replay::BodySource { name: t.name.clone(), text, seed: t.seed, glamour: 0.4, economy: vec![] };
    let (planet, eco) = dft_sim::replay::build_planet(data, &src)?;
    let core = planet.core.as_ref().map_or("none".to_string(), |c| c.name.clone());
    let core_r = planet.core.as_ref().map_or(0.0, |c| c.radius_m);
    let mut sim = Sim::new(World::new(planet), eco);
    let body_kg: f64 = sim.world.ledger.initial.iter().sum();
    let cutters_start = sim.eco.seed_swarm.start_harvesters as u64;
    // (After the arrival has set the swarm's own store.)
    let e_start = sim.energy;
    let mut e_min = sim.energy;
    let mut peak = 0u64;
    // (The mother swarm's length while it works: the exit draws it into its departure arc.)
    let mut mother_m: f64 = 0.0;
    let mut mother_share: f64 = 0.0;
    let step = 5.0;
    let mut t_s = 0.0;
    let mut core_s = None;
    while t_s < limit_min * 60.0 {
        t_s += step;
        sim.run(t_s);
        if sim.exit.phase == dft_sim::swarm::ExitPhase::None {
            e_min = e_min.min(sim.energy);
            mother_m = mother_m.max(sim.mother.half * 2.0 * sim.mother.radius);
            mother_share = mother_share.max(sim.mother.half / std::f64::consts::PI);
        }
        peak = peak.max(sim.harvesters_alive());
        if core_s.is_none() {
            core_s = sim.prize_view().and_then(|p| p.harvested_at);
        }
        if minutes && (t_s % if std::env::var_os("FIRSTRUNS_BOOKS").is_some() { 10.0 } else { 60.0 }).abs() < 1e-6 {
            eprintln!("  {} {}: {} cutters, eaten {:.0}%, held {:.1} t, energy {:.0}, mother {:.0} m", t.name, mins(t_s), sim.harvesters_alive(), sim.consumed_share() * 100.0, sim.mass / 1000.0, sim.energy, sim.mother.half * 2.0 * sim.mother.radius);
            if std::env::var_os("FIRSTRUNS_BOOKS").is_some() {
                eprintln!("    flocks (dry, dead, idle, trips, waiting, adrift): {:?}; loose {}", sim.flock_states(), sim.bodies.count());
                let ad: Vec<(i64, i64, i64)> = sim.bodies.adrift(&sim.world).iter().map(|b| ((b.kg / 1000.0) as i64, b.at.0 as i64, b.at.1 as i64)).collect();
                eprintln!("    adrift (t, x, y): {:?}; sites {:?}; mined {:.0} t", ad, sim.hubs.iter().map(|h| (h.x as i64, h.y as i64)).collect::<Vec<_>>(), sim.world.ledger.mined_kg() / 1000.0);
            }
        }
        if sim.launched_at.is_some() {
            break;
        }
    }
    let g = &sim.grid;
    if std::env::var_os("FIRSTRUNS_BOOKS").is_some() {
        eprintln!("{}: made {:?} spent {:?}; floating bodies taken {}, left in the air {}", t.name, g.made_by, g.spent_by, sim.grabbed, sim.bodies.count());
    }
    let made_cargo = g.made_by[dft_sim::energy::Source::Cargo as usize];
    let spent_up = g.spent_by[dft_sim::energy::Use::Upkeep as usize];
    let spent_cut = g.spent_by[dft_sim::energy::Use::Cutters as usize];
    let spent_parts = g.spent_by[dft_sim::energy::Use::Parts as usize];
    let parts: u64 = sim.parts.made.iter().sum();
    let parts_kg: f64 = sim.parts.made.iter().enumerate().map(|(k, n)| *n as f64 * sim.eco.recipe.part.get(k).map_or(0.0, |p| p.kg())).sum();
    Ok(Row {
        level,
        i,
        name: t.name.clone(),
        kind: t.kind.clone(),
        radius_m: t.radius_m,
        core,
        core_r,
        body_kg,
        core_s,
        launch_s: sim.launched_at,
        end_s: sim.time(),
        eaten: sim.consumed_share(),
        mined_kg: sim.world.ledger.mined_kg(),
        delivered_kg: sim.collected_mats.iter().sum(),
        credited_kg: sim.delivered_credited,
        fuel_kg: sim.fuel_kg,
        held_kg: sim.mass,
        e_start,
        // (What it still held as it left orbit: lost with the departure, units/exit.rs.)
        e_end: if sim.launched_at.is_some() { sim.exit.energy_lost } else { sim.energy },
        e_min,
        e_made_cargo: made_cargo,
        e_made_other: g.made_total - made_cargo,
        e_spent_upkeep: spent_up,
        e_spent_cutters: spent_cut,
        e_spent_parts: spent_parts,
        e_spent_other: g.spent_total - spent_up - spent_cut - spent_parts,
        e_short: g.short_total,
        brownout_s: sim.brownout_ticks as f64 * sim.eco.tick_s,
        parts,
        parts_kg,
        cutters_built: sim.harvesters_built,
        cutters_paid: sim.cutters_built_for_room,
        cutters_start,
        cutters_peak: peak.max(sim.prize.as_ref().map_or(0, |p| p.peak[0])),
        cutters_lost: sim.deaths,
        cutters_worn: sim.recycled,
        cutters_burned: sim.burned,
        cutters_crushed: sim.crushed,
        haulers: sim.haulers_built,
        mother_m,
        mother_share,
        wall_s: wall.elapsed().as_secs_f64(),
    })
}

const HEAD: &str = "level,i,name,kind,radius_m,core,core_r,body_t,core_s,launch_s,end_s,eaten,mined_t,delivered_t,credited_t,fuel_t,held_t,e_start,e_end,e_min,e_made_cargo,e_made_other,e_spent_upkeep,e_spent_cutters,e_spent_parts,e_spent_other,e_short,brownout_s,parts,parts_t,cutters_built,cutters_paid,cutters_start,cutters_peak,cutters_lost,cutters_burned,cutters_crushed,cutters_worn,haulers,mother_m,mother_share,wall_s\n";

fn line(r: &Row) -> String {
    let o = |x: Option<f64>| x.map_or(String::new(), |v| format!("{v:.0}"));
    format!(
        "{},{},{},{},{:.0},{},{:.1},{:.2},{},{},{:.0},{:.3},{:.2},{:.2},{:.2},{:.2},{:.2},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{},{:.2},{},{},{},{},{},{},{},{},{},{:.0},{:.3},{:.1}\n",
        r.level + 1, r.i, r.name, r.kind, r.radius_m, r.core, r.core_r, r.body_kg / 1000.0, o(r.core_s), o(r.launch_s), r.end_s, r.eaten,
        r.mined_kg / 1000.0, r.delivered_kg / 1000.0, r.credited_kg / 1000.0, r.fuel_kg / 1000.0, r.held_kg / 1000.0,
        r.e_start, r.e_end, r.e_min, r.e_made_cargo, r.e_made_other, r.e_spent_upkeep, r.e_spent_cutters, r.e_spent_parts, r.e_spent_other, r.e_short, r.brownout_s,
        r.parts, r.parts_kg / 1000.0, r.cutters_built, r.cutters_paid, r.cutters_start, r.cutters_peak, r.cutters_lost, r.cutters_burned, r.cutters_crushed, r.cutters_worn, r.haulers, r.mother_m, r.mother_share, r.wall_s
    )
}

/// Min, median and max of a column.
fn spread(v: &mut [f64]) -> (f64, f64, f64) {
    if v.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    v.sort_by(|a, b| a.total_cmp(b));
    (v[0], v[v.len() / 2], v[v.len() - 1])
}

fn summary(rows: &[Row]) -> String {
    let mut out = String::new();
    let levels: std::collections::BTreeSet<usize> = rows.iter().map(|r| r.level).collect();
    for l in levels {
        let rs: Vec<&Row> = rows.iter().filter(|r| r.level == l).collect();
        let done = rs.iter().filter(|r| r.core_s.is_some()).count();
        let col = |f: &dyn Fn(&Row) -> f64| spread(&mut rs.iter().map(|r| f(r)).collect::<Vec<_>>());
        let show = |name: &str, (a, b, c): (f64, f64, f64), unit: &str| format!("  {name:<34} {a:>10.1} {b:>10.1} {c:>10.1}  {unit}\n");
        let showt = |name: &str, (a, b, c): (f64, f64, f64)| format!("  {name:<34} {:>10} {:>10} {:>10}\n", mins(a), mins(b), mins(c));
        out.push_str(&format!("Rung {} ({} bodies; core taken in {} of them)            min     median        max\n", l + 1, rs.len(), done));
        out.push_str(&show("diameter", col(&|r| r.radius_m * 2.0), "m"));
        out.push_str(&show("body mass (1 m slice)", col(&|r| r.body_kg / 1000.0), "t"));
        out.push_str(&showt("time to the core", col(&|r| r.core_s.unwrap_or(f64::NAN))));
        out.push_str(&showt("time to launch", col(&|r| r.launch_s.unwrap_or(r.end_s))));
        out.push_str(&show("eaten", col(&|r| r.eaten * 100.0), "%"));
        out.push_str(&show("harvested (cut from the body)", col(&|r| r.mined_kg / 1000.0), "t"));
        out.push_str(&show("delivered to the mother swarm", col(&|r| r.delivered_kg / 1000.0), "t"));
        out.push_str(&show("burnt by cutters for flight", col(&|r| r.fuel_kg / 1000.0), "t"));
        out.push_str(&show("held at the end", col(&|r| r.held_kg / 1000.0), "t"));
        out.push_str(&show("energy at the start (store)", col(&|r| r.e_start), "E"));
        out.push_str(&show("energy made (cutters' cargo)", col(&|r| r.e_made_cargo), "E"));
        out.push_str(&show("energy made (anything else)", col(&|r| r.e_made_other), "E"));
        out.push_str(&show("energy spent: flight (from cargo)", col(&|r| r.e_spent_upkeep), "E"));
        out.push_str(&show("energy spent: building cutters", col(&|r| r.e_spent_cutters), "E"));
        out.push_str(&show("energy spent: parts", col(&|r| r.e_spent_parts), "E"));
        out.push_str(&show("energy spent: other", col(&|r| r.e_spent_other), "E"));
        out.push_str(&show("energy left at departure", col(&|r| r.e_end), "E"));
        out.push_str(&show("energy at its lowest", col(&|r| r.e_min), "E"));
        out.push_str(&show("brownout", col(&|r| r.brownout_s), "s"));
        out.push_str(&show("parts made", col(&|r| r.parts as f64), ""));
        out.push_str(&show("parts made (mass)", col(&|r| r.parts_kg / 1000.0), "t"));
        out.push_str(&show("cutters built (all)", col(&|r| r.cutters_built as f64), ""));
        out.push_str(&show("  of them paid for", col(&|r| r.cutters_paid as f64), ""));
        out.push_str(&show("  of them brought along", col(&|r| r.cutters_start as f64), ""));
        out.push_str(&show("  of them free (one a minute)", col(&|r| (r.cutters_built - r.cutters_paid - r.cutters_start.min(r.cutters_built - r.cutters_paid)) as f64), ""));
        out.push_str(&show("cutters at once (peak)", col(&|r| r.cutters_peak as f64), ""));
        out.push_str(&show("cutters lost", col(&|r| r.cutters_lost as f64), ""));
        out.push_str(&show("  of them burnt (heat)", col(&|r| r.cutters_burned as f64), ""));
        out.push_str(&show("  of them crushed", col(&|r| r.cutters_crushed as f64), ""));
        out.push_str(&show("cutters worn out (recycled)", col(&|r| r.cutters_worn as f64), ""));
        out.push_str(&show("haulers built", col(&|r| r.haulers as f64), ""));
        out.push_str(&show("mother swarm's length", col(&|r| r.mother_m), "m"));
        out.push_str(&show("  share of the way round", col(&|r| r.mother_share * 100.0), "%"));
        out.push_str(&show("wall time to play", col(&|r| r.wall_s), "s"));
        out.push('\n');
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let levels: usize = arg(&args, "--levels", 3);
    let per: usize = arg(&args, "--per", 34);
    let seed: u64 = arg(&args, "--seed", 1);
    // (More bodies: playthroughs seeded seed, seed+1, ...)
    let seeds: u64 = arg(&args, "--seeds", 1);
    let jobs: usize = arg(&args, "--jobs", 2);
    let limit: f64 = arg(&args, "--limit-min", 60.0);
    let out = PathBuf::from(arg(&args, "--out", "out/firstruns".to_string()));
    let minutes = args.iter().any(|a| a == "--minutes");
    let only: Option<String> = args.iter().position(|a| a == "--only").and_then(|i| args.get(i + 1)).cloned();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let camp = Campaign::load(&data).expect("campaign");
    let mut todo = Vec::new();
    for sd in seed..seed + seeds {
        for l in 0..levels {
            for i in 0..per {
                if let Some(o) = &only {
                    if *o != format!("{}:{}", l + 1, i) {
                        continue;
                    }
                }
                todo.push((l, i + per * (sd - seed) as usize, dft_sim::targets::pebble(&camp, sd, l, i)));
            }
        }
    }
    let _ = std::fs::create_dir_all(&out);
    let n = todo.len();
    println!("{n} pebbles, {jobs} at a time, to the core and the launch (limit {limit} min)");
    todo.reverse();
    let todo = std::sync::Arc::new(std::sync::Mutex::new(todo));
    let rows = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let started = std::time::Instant::now();
    let mut hs = Vec::new();
    for _ in 0..jobs.max(1) {
        let (todo, rows, data, camp) = (todo.clone(), rows.clone(), data.clone(), camp.clone());
        hs.push(std::thread::spawn(move || loop {
            let Some((l, i, t)) = todo.lock().unwrap().pop() else { break };
            match play(&data, &camp, l, i, &t, limit, minutes) {
                Ok(r) => {
                    let mut rs = rows.lock().unwrap();
                    rs.push(r.clone());
                    println!(
                        "[{}/{n}] rung {} {} {} {:.0} m, {} core r {:.1}: core {} launch {}, eaten {:.0}%, delivered {:.1} t, {} cutters built ({} paid), energy {:.0} -> {:.0} (low {:.0}), {:.1} s",
                        rs.len(), l + 1, r.name, r.kind, r.radius_m * 2.0, r.core, r.core_r,
                        r.core_s.map_or("never".into(), mins), r.launch_s.map_or("never".into(), mins), r.eaten * 100.0, r.delivered_kg / 1000.0,
                        r.cutters_built, r.cutters_paid, r.e_start, r.e_end, r.e_min, r.wall_s
                    );
                }
                Err(e) => println!("rung {} #{i} {}: {e}", l + 1, t.name),
            }
        }));
    }
    for h in hs {
        let _ = h.join();
    }
    let mut rows = rows.lock().unwrap().clone();
    rows.sort_by_key(|r| (r.level, r.i));
    let mut csv = String::from(HEAD);
    for r in &rows {
        csv.push_str(&line(r));
    }
    std::fs::write(out.join("runs.csv"), csv).expect("write runs.csv");
    let s = summary(&rows);
    std::fs::write(out.join("summary.txt"), &s).expect("write summary");
    println!("\n{s}{} runs in {:.0} s; {}", rows.len(), started.elapsed().as_secs_f64(), out.join("runs.csv").display());
}
