//! One run with chosen hulls (Benjamin, 30 Dec 2026: "make them all usable in your sims and allow a
//! full set of upgrades to be applied to each"): a body, a scenario, the hulls switched on (built by
//! the swarm itself, units/hulls.rs) and any other economy changes, played to the core and the
//! launch; with `--compare`, the same run without the hulls beside it.
//!
//!   cargo run --release --bin hullrun -- [--body tutorial-0-1km | --gen <kind>:<radius m>[:<core m>[:<seed>]]]
//!     [--scenario tutorial-0] [--hull tiller,sapper:elite:research,...] [--set "path=v;path+=v"]
//!     [--seed-off 0] [--limit-min 60] [--compare] [--minutes]
//!
//! `--hull k[:elite][:research]` switches a hull on (its sheet, data/hulls/<k>.toml), in its Elite
//! tier, with its run-tree branch open; `--set` is the master swarm's overlay ("hulls.x.keep=4",
//! "research.paths=0"). `--gen` makes a body as the survey array does (data/campaign.toml kinds:
//! "rubble pile", "stony shard", "metal-rich", "carbon-rich", "comet nucleus").

use dft_sim::master::{Campaign, Target};
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::{Path, PathBuf};

struct Args {
    body: String,
    made: Option<String>,
    scenario: Option<String>,
    hulls: Vec<String>,
    set: String,
    seed_off: u64,
    limit_min: f64,
    compare: bool,
    minutes: bool,
}

fn parse() -> Result<Args, String> {
    let mut a = Args { body: "tutorial-0-1km".into(), made: None, scenario: None, hulls: vec![], set: String::new(), seed_off: 0, limit_min: 60.0, compare: false, minutes: false };
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().ok_or(format!("{k} takes a value"));
        match k.as_str() {
            "--body" => a.body = v()?,
            "--gen" => a.made = Some(v()?),
            "--scenario" => a.scenario = Some(v()?),
            "--hull" => a.hulls.extend(v()?.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty())),
            "--set" => a.set = v()?,
            "--seed-off" => a.seed_off = v()?.parse().map_err(|e| format!("--seed-off: {e}"))?,
            "--limit-min" => a.limit_min = v()?.parse().map_err(|e| format!("--limit-min: {e}"))?,
            "--compare" => a.compare = true,
            "--minutes" => a.minutes = true,
            _ => return Err(format!("unknown argument {k}")),
        }
    }
    Ok(a)
}

/// The overlay switching the hulls on.
pub fn hull_overlay(hulls: &[String]) -> String {
    let mut v = Vec::new();
    for h in hulls {
        let mut parts = h.split(':');
        let k = parts.next().unwrap_or("");
        v.push(format!("hulls.{k}.enabled=1"));
        for p in parts {
            match p {
                "elite" => v.push(format!("hulls.{k}.elite=1")),
                "research" => v.push(format!("hulls.{k}.research=1")),
                _ => {}
            }
        }
    }
    v.join(";")
}

/// The body's text and seed, and its scenario.
fn body(data: &Path, a: &Args) -> Result<(String, String, u64, Option<String>), String> {
    if let Some(g) = &a.made {
        let camp = Campaign::load(data)?;
        let mut p = g.split(':');
        let kind = p.next().unwrap_or("rubble pile").to_string();
        let radius_m: f64 = p.next().and_then(|x| x.parse().ok()).unwrap_or(500.0);
        let core_m: f64 = p.next().and_then(|x| x.parse().ok()).unwrap_or((radius_m * 0.04).max(1.5));
        let seed: u64 = p.next().and_then(|x| x.parse().ok()).unwrap_or(4242);
        let t = Target { name: format!("GEN {}", radius_m as u64), kind, seed: seed + a.seed_off, radius_m, core_tier: 0, core_radius_m: core_m, ly: 0.1, eta_s: (0.0, 0.0, 0.0), grade: String::new() };
        let text = dft_sim::targets::body_text(&camp, &t)?;
        return Ok((t.name, text, t.seed, None));
    }
    let f = data.join("bodies").join(format!("{}.toml", a.body));
    let text = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
    let spec = dft_sim::spec::BodySpec::parse(&text)?;
    Ok((a.body.clone(), text, spec.seed + a.seed_off, spec.scenario.clone()))
}

fn mins(s: f64) -> String {
    format!("{}:{:02}", (s / 60.0) as u64, (s % 60.0) as u64)
}

fn play(data: &Path, a: &Args, with_hulls: bool) -> Result<(), String> {
    let wall = std::time::Instant::now();
    let (name, text, seed, own) = body(data, a)?;
    let scenario = a.scenario.clone().or(own).unwrap_or_else(|| "tutorial-0".into());
    let mut meta = a.set.clone();
    if with_hulls && !a.hulls.is_empty() {
        let h = hull_overlay(&a.hulls);
        meta = if meta.is_empty() { h } else { format!("{h};{meta}") };
    }
    let src = dft_sim::replay::BodySource { name: name.clone(), text, seed, glamour: 0.4, economy: vec![("scenario".into(), scenario.clone()), ("meta".into(), meta.clone())] };
    let (planet, eco) = dft_sim::replay::build_planet(data, &src)?;
    let mut sim = Sim::new(World::new(planet), eco);
    let body_kg: f64 = sim.world.ledger.initial.iter().sum();
    println!("== {} ({:.0} kt, radius {:.0} m), scenario {scenario}, {}", name, body_kg / 1e6, sim.world.planet.radius, if with_hulls && !a.hulls.is_empty() { format!("hulls {}", a.hulls.join(",")) } else { "no hulls".into() });
    if !meta.is_empty() {
        println!("   overlay: {meta}");
    }
    let mut t_s = 0.0;
    let mut core_s = None;
    let mut peak = 0u64;
    let mut seen = std::collections::HashSet::new();
    while t_s < a.limit_min * 60.0 {
        t_s += 10.0;
        sim.run(t_s);
        peak = peak.max(sim.harvesters_alive());
        if core_s.is_none() {
            core_s = sim.prize_view().and_then(|p| p.harvested_at);
        }
        if a.minutes && (t_s % 60.0).abs() < 1e-6 {
            let hulls: Vec<String> = sim.eco.hulls.iter().filter(|(_, h)| h.enabled).map(|(k, _)| format!("{k} {}", sim.hull_count(k))).collect();
            let rs: Vec<String> = sim.research_view().iter().map(|b| format!("{} {}/{}", b.name, b.done, b.total)).collect();
            println!("  {:>6}  cutters {:>5}  eaten {:>5.1}%  held {:>8.1} t  energy {:>7.0}/{:>7.0}  [{}]  research [{}]", mins(t_s), sim.harvesters_alive(), sim.consumed_share() * 100.0, sim.mass / 1000.0, sim.energy, sim.grid.cap, hulls.join(", "), rs.join(", "));
            for l in sim.director_log.iter() {
                if seen.insert(l.clone()) && (l.contains("finishes a") || l.contains("research:")) {
                    println!("          | {l}");
                }
            }
        }
        if sim.launched_at.is_some() {
            break;
        }
    }
    let g = &sim.grid;
    let rep = sim.run_report();
    println!("   core {}  launch {}  game {}  eaten {:.1}%  mined {:.1} kt  haul {:.1} kt  wall {:.1} s",
        core_s.map_or("NOT TAKEN".into(), mins), sim.launched_at.map_or("-".into(), mins), mins(sim.time()), sim.consumed_share() * 100.0, sim.world.ledger.mined_kg() / 1e6, rep.haul_kg / 1e6, wall.elapsed().as_secs_f64());
    println!("   cutters built {}  peak {}  crushed {}  burned {}  starved {}  worn out {}  haulers built {}", sim.harvesters_built, peak, sim.crushed, sim.burned, sim.starved, sim.recycled, sim.haulers_built);
    let made: Vec<String> = dft_sim::energy::SOURCE_NAMES.iter().zip(g.made_by.iter()).filter(|(_, v)| **v > 0.5).map(|(s, v)| format!("{s} {v:.0}")).collect();
    let spent: Vec<String> = dft_sim::energy::USE_NAMES.iter().zip(g.spent_by.iter()).filter(|(_, v)| **v > 0.5).map(|(s, v)| format!("{s} {v:.0}")).collect();
    println!("   energy made (E, 4 MJ each): {}", made.join(", "));
    println!("   energy spent (E): {}", spent.join(", "));
    let research: Vec<String> = sim.research.done.iter().map(|&(t, b, l, n)| format!("{} {}", mins(t), sim.research_done_name(b, l, n))).collect();
    if !research.is_empty() {
        println!("   research ({:.0} t, {:.0} E): {}", sim.research.spent.0 / 1000.0, sim.research.spent.1, research.join("; "));
    }
    let book = sim.hull_book();
    for (k, n) in &book.built {
        let (kg, e) = book.spent.get(k).copied().unwrap_or_default();
        let (sk, se) = book.short_s.get(k).copied().unwrap_or_default();
        println!("   hull {k}: built {n}, spent {:.1} t and {:.0} E, short of mass {:.0} s, of energy {:.0} s", kg / 1000.0, e, sk, se);
    }
    for (k, (sk, se)) in &book.short_s {
        if !book.built.contains_key(k) {
            println!("   hull {k}: none built; short of mass {sk:.0} s, of energy {se:.0} s");
        }
    }
    for (k, (w, th, h)) in sim.rig_work() {
        println!("   {k} at work now: {:.1} t worked, {:.1} t thrown, {h} cutters harmed", w / 1000.0, th / 1000.0);
    }
    let u = sim.specialist_report();
    if u.iter().any(|(_, v)| *v > 0.0) {
        let v: Vec<String> = u.iter().filter(|(_, v)| *v > 0.0).map(|(k, v)| format!("{k} {v:.0}")).collect();
        println!("   specialists: {}", v.join(", "));
    }
    Ok(())
}

fn main() {
    let a = match parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("hullrun: {e}");
            std::process::exit(2);
        }
    };
    let data = PathBuf::from("data");
    if a.compare {
        if let Err(e) = play(&data, &a, false) {
            eprintln!("hullrun: {e}");
        }
    }
    if let Err(e) = play(&data, &a, true) {
        eprintln!("hullrun: {e}");
        std::process::exit(1);
    }
}
