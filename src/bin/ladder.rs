//! The economy ladder (Benjamin, 30 Dec 2026: "I'd like a full economy test as we work up the meta
//! tree to find where our roadblocks occur ... a ramping ability for us to consume larger planets,
//! purchase meta upgrades, and iterate through our in-run tech tree"). A whole playthrough, headless:
//!
//! - **The bodies.** The first meals are the pebbles (data/campaign.toml `[pebble]`), then
//!   generated bodies of growing radius (`--radii`), each kind in turn. The player moves up a size
//!   when the last core came within `--target-min`; otherwise it eats another of the same size.
//! - **The starter swarm.** Always the small start (data/scenarios/pebble.toml), with every meta
//!   upgrade bought over it (src/master.rs `economy_overlay`): nothing is given that wasn't bought.
//! - **In a run.** The run tree researches every open branch at once with even weights (the hulls'
//!   own branches, data/hulls); the swarm builds every hull it has unlocked while there is work.
//! - **At home.** The book is kept as the game keeps it (finish_run: the core into the vault, the
//!   pulse, the haul by material; launch: the starter's load). Then the meta tree is bought greedily:
//!   the reachable, affordable upgrade earliest in its order (data/hulls `order`; Benjamin's order),
//!   again until nothing can be afforded.
//! - No lottery and no director-fired weapons (Benjamin, 30 Dec).
//!
//! It stops at `--runs`, at the last size eaten under target, or at a roadblock: `--stuck` runs in
//! a row at one size without the core in time. Writes out/ladder/runs.csv and log.txt.
//!
//!   cargo run --release --bin ladder -- [--seed 1] [--runs 60] [--limit-min 60] [--target-min 25]
//!     [--stuck 4] [--radii 100,140,...] [--out out/ladder]

use dft_sim::master::{Campaign, Master, Target};
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

struct Args {
    seed: u64,
    runs: usize,
    limit_min: f64,
    target_min: f64,
    stuck: usize,
    radii: Vec<f64>,
    out: PathBuf,
    starter: String,
    greedy: bool,
    /// Write each run's minute-by-minute samples (out/<dir>/trace.csv): for fitting the fast model.
    trace: bool,
    /// The in-run AI module (Benjamin, 31 Dec: "he enables the in run AI to do it for him"):
    /// every 30 s the run tree's weights go to what binds the swarm now.
    smart: bool,
    /// The in-run AI module as the game has it (Sim::auto_research_weights).
    cheap: bool,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        seed: 1,
        runs: 60,
        limit_min: 60.0,
        target_min: 25.0,
        stuck: 4,
        radii: vec![100.0, 140.0, 200.0, 280.0, 380.0, 500.0, 650.0, 850.0, 1100.0, 1400.0, 1800.0, 2300.0, 3000.0],
        out: PathBuf::from("out/ladder"),
        starter: "pebble".into(),
        greedy: false,
        trace: false,
        smart: false,
        cheap: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().ok_or(format!("{k} takes a value"));
        match k.as_str() {
            "--seed" => a.seed = v()?.parse().map_err(|e| format!("{k}: {e}"))?,
            "--runs" => a.runs = v()?.parse().map_err(|e| format!("{k}: {e}"))?,
            "--limit-min" => a.limit_min = v()?.parse().map_err(|e| format!("{k}: {e}"))?,
            "--target-min" => a.target_min = v()?.parse().map_err(|e| format!("{k}: {e}"))?,
            "--stuck" => a.stuck = v()?.parse().map_err(|e| format!("{k}: {e}"))?,
            "--radii" => a.radii = v()?.split(',').filter_map(|x| x.trim().parse().ok()).collect(),
            "--out" => a.out = PathBuf::from(v()?),
            "--starter" => a.starter = v()?,
            "--greedy" => a.greedy = true,
            "--trace" => a.trace = true,
            "--research" => {
                let m = v()?;
                a.smart = m == "smart";
                a.cheap = m == "auto";
            }
            _ => return Err(format!("unknown argument {k}")),
        }
    }
    Ok(a)
}

fn mins(s: f64) -> String {
    format!("{}:{:02}", (s / 60.0) as u64, (s % 60.0) as u64)
}

fn t(kg: f64) -> String {
    if kg >= 1e9 {
        format!("{:.2} Mt", kg / 1e9)
    } else if kg >= 1e6 {
        format!("{:.1} kt", kg / 1e6)
    } else {
        format!("{:.1} t", kg / 1e3)
    }
}

/// The body for step `size` (0..: the pebbles, then the radii), the `n`th of that size.
fn body_for(camp: &Campaign, a: &Args, size: usize, n: usize) -> Target {
    let pebbles = camp.pebble.diameters_m.len();
    if size < pebbles {
        return dft_sim::targets::pebble(camp, a.seed, size, n);
    }
    let r = a.radii[(size - pebbles).min(a.radii.len() - 1)];
    let h = |k: u64| dft_sim::noise::hash(a.seed, size as i64, n as i64, k ^ 0x1ADD);
    let kind = &camp.kind[(size + n) % camp.kind.len()];
    let radius_m = (r * (0.92 + 0.16 * dft_sim::noise::unit(h(1)))).round();
    Target {
        name: format!("L{} {}", size + 1, n + 1),
        kind: kind.name.clone(),
        seed: h(2) % 1_000_000 + 10_000,
        radius_m,
        core_tier: 0,
        core_radius_m: (radius_m * 0.04).round().max(2.0),
        ly: (kind.ly.0 * 10.0).round() / 10.0,
        eta_s: (0.0, 0.0, 0.0),
        grade: String::new(),
    }
}

/// What one run did, beyond the book's report.
struct Played {
    core_s: Option<f64>,
    game_s: f64,
    eaten: f64,
    mined: f64,
    peak: u64,
    brownout_s: f64,
    e_made: f64,
    e_spent: f64,
    research: Vec<String>,
    hulls: Vec<String>,
    short: Vec<String>,
    report: dft_sim::master::RunReport,
    wall: f64,
    branches: String,
    /// Energy made by source and spent by use (E), named.
    e_by: String,
    /// Minute-by-minute samples (with `--trace`): csv rows less the run's number.
    trace: Vec<String>,
}

fn play(data: &Path, a: &Args, target: &Target, meta: &str) -> Result<Played, String> {
    let wall = std::time::Instant::now();
    let camp = Campaign::load(data)?;
    let text = dft_sim::targets::body_text(&camp, target)?;
    let src = dft_sim::replay::BodySource { name: target.name.clone(), text, seed: target.seed, glamour: 0.4, economy: vec![("scenario".into(), a.starter.clone()), ("meta".into(), meta.to_string())] };
    let (planet, eco) = dft_sim::replay::build_planet(data, &src)?;
    let mut sim = Sim::new(World::new(planet), eco);
    let mut t_s = 0.0;
    let mut core_s = None;
    let mut peak = 0u64;
    let mut trace = Vec::new();
    while t_s < a.limit_min * 60.0 {
        t_s += 10.0;
        sim.run(t_s);
        peak = peak.max(sim.harvesters_alive());
        if a.smart && (t_s as u64) % 30 == 0 {
            smart_weights(&mut sim);
        }
        if a.cheap && (t_s as u64) % 30 == 0 {
            let w = sim.auto_research_weights();
            sim.set_research_weights(&w);
        }
        if std::env::var("DFT_LADDERDBG").is_ok() && t_s <= 900.0 && (t_s as u64) % 30 == 0 {
            let av = sim.arrival_view();
            let stock: f64 = sim.stock.kg.iter().sum();
            eprintln!("ladderdbg {t_s:.0} s: cutters {} haulers {} mass {:.0} stock {:.0} energy {:.0}/{:.0} arrival phase {} parts {:?}", sim.harvesters_alive(), sim.haulers.len(), sim.mass, stock, sim.energy, sim.grid.cap, av.phase, sim.parts.n);
        }
        if a.trace && (t_s as u64) % 60 == 0 {
            let g = &sim.grid;
            let hulls: usize = sim.hull_book().built.values().map(|&n| n as usize).sum();
            trace.push(format!(
                "{:.0},{},{},{:.0},{:.4},{:.0},{:.0},{:.0},{:.0},{:.0},{},{}",
                t_s, sim.harvesters_alive(), sim.haulers.len(), sim.world.ledger.mined_kg(), sim.consumed_share(), sim.mass, sim.energy, g.cap,
                g.made_by.iter().sum::<f64>(), g.spent_by.iter().sum::<f64>(), sim.research.done.len(), hulls
            ));
        }
        if core_s.is_none() {
            core_s = sim.prize_view().and_then(|p| p.harvested_at);
        }
        if sim.launched_at.is_some() {
            break;
        }
    }
    // (A run cut off at the limit still goes home with what it holds: the exit is not played.)
    let report = sim.run_report();
    let g = &sim.grid;
    let research: Vec<String> = sim.research.done.iter().map(|&(_, b, l, n)| sim.research_done_name(b, l, n)).collect();
    let book = sim.hull_book();
    let hulls: Vec<String> = book.built.iter().map(|(k, n)| format!("{k} {n}")).collect();
    let short: Vec<String> = book.short_s.iter().filter(|(_, (m, e))| *m + *e > 0.0).map(|(k, (m, e))| format!("{k} (mass {m:.0} s, energy {e:.0} s)")).collect();
    let made: Vec<String> = g.made_by.iter().enumerate().filter(|(_, e)| **e >= 1.0).map(|(i, e)| format!("{} {:.0}", dft_sim::energy::SOURCE_NAMES[i], e)).collect();
    let spent: Vec<String> = g.spent_by.iter().enumerate().filter(|(_, e)| **e >= 1.0).map(|(i, e)| format!("{} {:.0}", dft_sim::energy::USE_NAMES[i], e)).collect();
    let e_by = format!("made by {}; spent on {}", made.join(", "), spent.join(", "));
    let branches = sim.research_view().iter().map(|b| format!("{} {}/{}", b.name, b.done, b.total)).collect::<Vec<_>>().join(", ");
    Ok(Played {
        core_s,
        game_s: sim.time(),
        eaten: sim.consumed_share(),
        mined: sim.world.ledger.mined_kg(),
        peak,
        brownout_s: sim.brownout_ticks as f64 * sim.eco.tick_s,
        e_made: g.made_by.iter().sum(),
        e_spent: g.spent_by.iter().sum(),
        research,
        hulls,
        short,
        report,
        wall: wall.elapsed().as_secs_f64(),
        branches,
        e_by,
        trace,
    })
}

/// The in-run AI module: the run tree's weights to what binds the swarm now. Short of energy (the
/// store near empty), the energy branch first; otherwise the cutters and the haulers; every other
/// open branch kept going.
fn smart_weights(sim: &mut Sim) {
    let short = sim.energy < 0.15 * sim.grid.cap.max(1.0);
    let w: Vec<f64> = sim
        .eco
        .research
        .branch
        .iter()
        .map(|b| match (b.name.as_str(), short) {
            ("energy", true) => 4.0,
            ("cutters", true) => 1.5,
            ("cutters", false) => 3.0,
            ("haulers", false) => 2.0,
            _ => 1.0,
        })
        .collect();
    sim.set_research_weights(&w);
}

/// Buy the meta tree in its order (first levels before second levels): the reachable upgrade earliest in it, if it can be paid for,
/// again until the next can't (then the player saves for it; `greedy` buys whatever is affordable).
fn shop(camp: &Campaign, m: &mut Master, reserve_kg: f64, greedy: bool) -> Vec<String> {
    let mut bought = Vec::new();
    loop {
        let afford = |u: &dft_sim::master::UpgradeSpec| {
            let Some((kg, cores)) = m.cost(camp, &u.key) else { return false };
            kg <= m.mass_kg() - reserve_kg && cores <= m.core_value + 1e-9 && m.cost_n(camp, &u.key) <= m.cores_free()
        };
        let mut cands: Vec<&dft_sim::master::UpgradeSpec> = camp.upgrade.iter().filter(|u| m.level(&u.key) < u.max && m.can_reach(camp, &u.key)).collect();
        // (First levels in the tree's order, then second levels, and so on: buying every level of
        // one before the next, the player saved for Warp coils 3 while the furnace upgrades
        // waited, 30 Dec.)
        cands.sort_by(|x, y| m.level(&x.key).cmp(&m.level(&y.key)).then(x.order.total_cmp(&y.order)));
        let pick = if greedy { cands.into_iter().find(|u| afford(u)) } else { cands.first().copied().filter(|u| afford(u)) };
        let Some(u) = pick else { break };
        let key = u.key.clone();
        let lv = m.level(&key) + 1;
        if m.buy(camp, &key).is_err() {
            break;
        }
        bought.push(if u.max > 1 { format!("{} {lv}", u.name) } else { u.name.clone() });
    }
    bought
}

/// What the meta tree offers next that can't be bought yet, and why.
fn wanting(camp: &Campaign, m: &Master) -> String {
    let mut c: Vec<&dft_sim::master::UpgradeSpec> = camp.upgrade.iter().filter(|u| m.level(&u.key) == 0 && m.can_reach(camp, &u.key)).collect();
    c.sort_by(|x, y| x.order.total_cmp(&y.order));
    let Some(u) = c.first() else { return "nothing left to unlock".into() };
    let (kg, cores) = m.cost(camp, &u.key).unwrap_or_default();
    let n = m.cost_n(camp, &u.key);
    format!("next unlock {}: {} cores ({} free), {:.0} core value ({:.0} held), {} ({} held)", u.name, n, m.cores_free(), cores, m.core_value, t(kg), t(m.mass_kg()))
}

fn main() {
    let a = match parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("ladder: {e}");
            std::process::exit(2);
        }
    };
    let data = PathBuf::from("data");
    let camp = match Campaign::load(&data) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("ladder: {e}");
            std::process::exit(1);
        }
    };
    std::fs::create_dir_all(&a.out).ok();
    let mut m = Master::new(a.seed, &camp);
    let mut log = String::new();
    let mut tcsv = String::from("run,size,radius_m,t_s,cutters,haulers,mined_kg,eaten,mass_kg,energy,cap,e_made,e_spent,research_n,hulls_built\n");
    let mut csv = String::from("run,size,name,kind,radius_m,body_kt,core_min,game_min,eaten,mined_kt,haul_kt,left_kt,home_kt,hold_kt,cores,cores_free,core_value,cutters_built,peak,lost,brownout_s,e_made,e_spent,research_n,hulls,bought,wall_s\n");
    let sizes = camp.pebble.diameters_m.len() + a.radii.len();
    let (mut size, mut n_at, mut fails) = (0usize, 0usize, 0usize);
    let say = |log: &mut String, s: String| {
        println!("{s}");
        log.push_str(&s);
        log.push('\n');
    };
    say(&mut log, format!("The economy ladder: seed {}, {} sizes (pebbles {:?} m across, then radii {:?} m), target {} min, limit {} min, starter scenario {}", a.seed, sizes, camp.pebble.diameters_m, a.radii, a.target_min, a.limit_min, a.starter));
    for run in 0..a.runs {
        let target = body_for(&camp, &a, size, n_at);
        // (The first meal is given; every later one takes its starter swarm from the hold.)
        let starter = dft_sim::economy::Economy::load_scenario_over(&data.join("economy.toml").to_string_lossy(), &data.join("scenarios").join(format!("{}.toml", a.starter)).to_string_lossy(), &[], &m.economy_overlay(&camp)).map(|e| dft_sim::master::starter_kg(&e)).unwrap_or(0.0);
        if run == 0 {
            m.away = Some(dft_sim::master::Away { target: target.clone(), left_day: m.days, took_kg: 0.0 });
        } else if let Err(e) = m.launch(&camp, target.clone(), starter) {
            say(&mut log, format!("ROADBLOCK at run {}: can't send the starter swarm: {e}", run + 1));
            break;
        }
        let meta = m.economy_overlay(&camp);
        let p = match play(&data, &a, &target, &meta) {
            Ok(p) => p,
            Err(e) => {
                say(&mut log, format!("run {} failed: {e}", run + 1));
                break;
            }
        };
        let body_kg: f64 = p.mined / p.eaten.max(1e-6);
        let taken = p.core_s.is_some_and(|c| c <= a.limit_min * 60.0);
        let rep = p.report.clone();
        let trip = m.finish_run(&camp, rep.clone());
        // (Keeping back what the next starter swarm and its pulse take: twice this one's, as the
        // starter grows with what is bought.)
        let bought = if a.greedy { shop(&camp, &mut m, 2.0 * starter * 1.7, true) } else { m.auto_shop(&camp, 2.0 * starter * 1.7) };
        let lost = rep.crushed + rep.burned + rep.starved;
        say(&mut log, format!(
            "\n#{:<2} size {:>2} {:<14} {:<13} r {:>5.0} m  {:>10}  core {:>9}  game {:>6}  eaten {:>5.1}%  wall {:.0} s",
            run + 1, size + 1, target.name, target.kind, target.radius_m, t(body_kg), p.core_s.map_or("NOT TAKEN".into(), mins), mins(p.game_s), p.eaten * 100.0, p.wall
        ));
        say(&mut log, format!("    haul {} (left behind {}), home {} after the pulse; hold {}; cores {} ({} free), value {:.1}", t(rep.haul_kg), t(rep.left_kg), t(trip.arrive_kg), t(m.mass_kg()), m.cores.len(), m.cores_free(), m.core_value));
        say(&mut log, format!("    cutters built {} (peak {}, lost {}), haulers {}; energy made {:.0} E, spent {:.0} E, brownout {:.0} s", rep.cutters_built, p.peak, lost, rep.haulers_built, p.e_made, p.e_spent, p.brownout_s));
        say(&mut log, format!("    energy {}", p.e_by));
        if !p.branches.is_empty() {
            say(&mut log, format!("    research {} levels ({} t, {:.0} E): {}", p.research.len(), (rep.research_kg / 1000.0).round(), rep.research_e, p.branches));
        }
        if !p.hulls.is_empty() {
            say(&mut log, format!("    hulls built: {}", p.hulls.join(", ")));
        }
        if !p.short.is_empty() {
            say(&mut log, format!("    hulls wanted but unpaid: {}", p.short.join(", ")));
        }
        say(&mut log, format!("    bought: {}", if bought.is_empty() { "nothing".to_string() } else { bought.join(", ") }));
        say(&mut log, format!("    {}", wanting(&camp, &m)));
        say(&mut log, format!("    starter swarm {}, kept back for the next launch {}", t(starter), t(2.0 * starter * 1.7)));
        let mut row = String::new();
        let _ = writeln!(
            row,
            "{},{},{},{},{:.0},{:.0},{},{:.1},{:.3},{:.1},{:.1},{:.1},{:.1},{:.1},{},{},{:.2},{},{},{},{:.0},{:.0},{:.0},{},\"{}\",\"{}\",{:.1}",
            run + 1, size + 1, target.name, target.kind, target.radius_m, body_kg / 1e6, p.core_s.map_or(String::new(), |c| format!("{:.2}", c / 60.0)), p.game_s / 60.0, p.eaten, p.mined / 1e6, rep.haul_kg / 1e6, rep.left_kg / 1e6, trip.arrive_kg / 1e6, m.mass_kg() / 1e6, m.cores.len(), m.cores_free(), m.core_value, rep.cutters_built, p.peak, lost, p.brownout_s, p.e_made, p.e_spent, p.research.len(), p.hulls.join(" "), bought.join("; "), p.wall
        );
        csv.push_str(&row);
        if a.trace {
            for r in &p.trace {
                let _ = writeln!(tcsv, "{},{},{:.0},{r}", run + 1, size + 1, target.radius_m);
            }
            std::fs::write(a.out.join("trace.csv"), &tcsv).ok();
        }
        std::fs::write(a.out.join("runs.csv"), &csv).ok();
        std::fs::write(a.out.join("log.txt"), &log).ok();
        // Up a size when the core came in time; else another of this size, till stuck.
        if taken && p.core_s.unwrap_or(f64::MAX) <= a.target_min * 60.0 {
            fails = 0;
            if size + 1 >= sizes {
                say(&mut log, "\nThe last size eaten under target: the ladder is climbed.".into());
                break;
            }
            size += 1;
            n_at = 0;
        } else {
            fails += 1;
            n_at += 1;
            if fails >= a.stuck {
                say(&mut log, format!("\nROADBLOCK: {} runs at size {} (radius about {:.0} m) without the core inside {} min.", fails, size + 1, target.radius_m, a.target_min));
                break;
            }
        }
    }
    std::fs::write(a.out.join("runs.csv"), &csv).ok();
    std::fs::write(a.out.join("log.txt"), &log).ok();
}
