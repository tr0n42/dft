//! Whole playthroughs in the fast model (src/progression/; data/progression.toml), for every kind
//! of player (Benjamin, 31 Dec 2026: "try playing through with varying degrees of idleness ...
//! I'd emphasize building per-playthrough statistics").
//!
//!   cargo run --release --bin playthrough -- [--profile NAME|all] [--seeds N] [--max-h 200]
//!     [--reset-at H|never] [--price-kg X] [--price-cores X] [--set stat=value,...]
//!     [--node key.field=value,...] [--out out/playthrough] [--quiet]
//!
//! Writes, per playthrough, <out>/<profile>-<seed>.csv (a row a run) and <out>/<profile>-<seed>.txt
//! (its story), and <out>/summary.txt across them all.

use dft_sim::progression::ai::Player;
use dft_sim::progression::play::{Playthrough, ResetRule, Row, Summary};
use dft_sim::progression::Progression;
use std::fmt::Write as _;
use std::path::PathBuf;

struct Args {
    profile: String,
    seeds: u64,
    max_h: f64,
    reset: ResetRule,
    price_kg: f64,
    price_cores: f64,
    price_stage: f64,
    research_cost: f64,
    research_mode: Option<String>,
    lottery: Option<String>,
    meta: Option<String>,
    set: Vec<(String, f64)>,
    node: Vec<(String, String, f64)>,
    out: PathBuf,
    quiet: bool,
    data: PathBuf,
    /// Replay the full simulation's ladder runs (runs.csv) in the model and compare core times.
    calibrate: Vec<PathBuf>,
    /// With --calibrate: search the base stats for the best fit.
    fit: bool,
}

fn parse() -> Result<Args, String> {
    let mut a = Args {
        profile: "all".into(),
        seeds: 3,
        max_h: 200.0,
        reset: ResetRule::AtHours(60.0),
        price_kg: 1.0,
        price_cores: 1.0,
        price_stage: 1.0,
        research_cost: 1.0,
        research_mode: None,
        lottery: None,
        meta: None,
        set: Vec::new(),
        node: Vec::new(),
        out: PathBuf::from("out/playthrough"),
        quiet: false,
        data: PathBuf::from("data/progression.toml"),
        calibrate: Vec::new(),
        fit: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(k) = it.next() {
        let mut v = || it.next().ok_or(format!("{k} takes a value"));
        let num = |s: String| s.parse::<f64>().map_err(|e| format!("{s}: {e}"));
        match k.as_str() {
            "--profile" => a.profile = v()?,
            "--seeds" => a.seeds = v()?.parse().map_err(|e| format!("{k}: {e}"))?,
            "--max-h" => a.max_h = num(v()?)?,
            "--reset-at" => {
                let s = v()?;
                a.reset = if s == "never" { ResetRule::Never } else { ResetRule::AtHours(num(s)?) };
            }
            "--price-kg" => a.price_kg = num(v()?)?,
            "--price-cores" => a.price_cores = num(v()?)?,
            "--price-stage" => a.price_stage = num(v()?)?,
            "--research-cost" => a.research_cost = num(v()?)?,
            "--research-mode" => a.research_mode = Some(v()?),
            "--lottery" => a.lottery = Some(v()?),
            "--meta" => a.meta = Some(v()?),
            "--set" => {
                for kv in v()?.split(',') {
                    let (k, x) = kv.split_once('=').ok_or(format!("--set {kv}: stat=value"))?;
                    a.set.push((k.trim().to_string(), num(x.trim().to_string())?));
                }
            }
            "--node" => {
                for kv in v()?.split(',') {
                    let (k, x) = kv.split_once('=').ok_or(format!("--node {kv}: key.field=value"))?;
                    let (key, field) = k.split_once('.').ok_or(format!("--node {kv}: key.field=value"))?;
                    a.node.push((key.trim().to_string(), field.trim().to_string(), num(x.trim().to_string())?));
                }
            }
            "--out" => a.out = PathBuf::from(v()?),
            "--data" => a.data = PathBuf::from(v()?),
            "--quiet" => a.quiet = true,
            "--calibrate" => a.calibrate = v()?.split(',').map(PathBuf::from).collect(),
            "--fit" => a.fit = true,
            _ => return Err(format!("unknown argument {k}")),
        }
    }
    Ok(a)
}

fn kg(x: f64) -> String {
    const U: [(f64, &str); 8] = [(1e21, "Zt"), (1e18, "Et"), (1e15, "Pt"), (1e12, "Tt"), (1e9, "Gt"), (1e6, "Mt"), (1e3, "kt"), (1.0, "t")];
    let t = x / 1000.0;
    for (u, n) in U {
        if t >= u {
            return format!("{:.2} {n}", t / u);
        }
    }
    format!("{:.0} kg", x)
}

fn dist(m: f64) -> String {
    if m >= 1000.0 {
        format!("{:.1} km", m / 1000.0)
    } else {
        format!("{m:.0} m")
    }
}

fn mins(s: f64) -> String {
    format!("{}:{:02}", (s / 60.0) as u64, (s % 60.0) as u64)
}

fn row_csv(r: &Row) -> String {
    let res = &r.result;
    let b = res.bound_s;
    let tot = (b[0] + b[1] + b[2]).max(1e-9);
    format!(
        "{},{},{:.3},{},{:.0},{:.4e},{},{:.0},{},{:.0},{:.4e},{:.4e},{},{:.3},{:.3},{:.3},{:.4e},{:.4e},{:.1},{:.4e},{:.1},{:.1},\"{}\"\n",
        r.run, r.galaxy, r.wall_h, r.class, r.radius_m, r.mass, r.pick, r.eta_s,
        res.core_s.map_or(String::new(), |c| format!("{c:.0}")), res.game_s, res.home_kg, res.peak_x, res.levels_total(),
        b[0] / tot, b[1] / tot, b[2] / tot, r.held_mass, r.frontier, r.core_value, r.site_kg, r.luck, r.speed, r.bought.join("; ")
    )
}

fn story(p: &Progression, pt: &Playthrough) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "Playthrough: {} (seed {}), {} runs, {:.1} wall hours", pt.player.name, pt.seed, pt.run_n, pt.wall_s / 3600.0);
    for r in &pt.rows {
        let res = &r.result;
        let _ = writeln!(
            s,
            "#{:<4} g{} {:>6.2} h  {:<5} {:<11} r {:>10}  {:>10}  eta {:>7}  core {:>9}  run {:>7} @{}x  home {:>10}  lv {:>3}  held {:>10}  cv {:>9.1}{}",
            r.run, r.galaxy, r.wall_h, r.pick, r.class, dist(r.radius_m), kg(r.mass), mins(r.eta_s.min(99999.0)),
            res.core_s.map_or("NOT TAKEN".into(), mins), mins(res.game_s), r.speed, kg(res.home_kg), res.levels_total(), kg(r.held_mass), r.core_value,
            if r.site_kg > 0.0 { format!("  sites {}", kg(r.site_kg)) } else { String::new() }
        );
        let st = &r.stats;
        let _ = writeln!(s, "        swarm: x0 {} power {:.3e} herd {:.2e} e_kg {:.3} y {:.3} depth {} core_share {:.2} research {:.2} carry {}  run tree {}", kg(st.x0), st.power, st.herd, st.e_kg, st.y, dist(st.depth), st.core_share, st.research, kg(st.carry), res.levels.iter().filter(|(_, n)| *n > 0).map(|(b, n)| format!("{b} {n}")).collect::<Vec<_>>().join(" "));
        if !r.bought.is_empty() {
            let _ = writeln!(s, "        bought: {}", r.bought.join(", "));
        }
    }
    let _ = writeln!(s, "\n{}", summary_line(p, &pt.summary));
    s
}

fn summary_line(_p: &Progression, m: &Summary) -> String {
    let classes = m.class_h.iter().map(|(c, h)| format!("{c} {h:.1} h")).collect::<Vec<_>>().join(", ");
    format!(
        "{:<10} seed {:<3} {}  runs {:<4} wall {:>6.1} h  resets at {}  bought {:<4} longest dry {:.1} h (from {:.1} h)  spins {} (luck {:.0}% off)  capstones: {}\n           first eaten: {}",
        m.player, m.seed,
        if m.won { format!("WON at {:>6.1} h", m.win_h) } else { "not won        ".into() },
        m.runs, m.wall_h,
        if m.reset_h.is_empty() { "-".into() } else { m.reset_h.iter().map(|h| format!("{h:.1} h")).collect::<Vec<_>>().join(", ") },
        m.bought, m.longest_dry_h, m.longest_dry_at_h, m.spins, m.luck_cut * 100.0,
        if m.capstones.is_empty() { "none".into() } else { m.capstones.join(", ") },
        classes
    )
}

fn main() {
    let a = match parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("playthrough: {e}");
            std::process::exit(2);
        }
    };
    let mut p = match Progression::load(&a.data) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("playthrough: {e}");
            std::process::exit(1);
        }
    };
    for (k, v) in &a.set {
        match p.base.get_mut(k) {
            Some(s) => *s = *v,
            None => {
                eprintln!("playthrough: --set: no stat {k}");
                std::process::exit(2);
            }
        }
    }
    for (key, field, v) in &a.node {
        let Some(n) = p.node.iter_mut().find(|n| &n.key == key) else {
            eprintln!("playthrough: --node: no node {key}");
            std::process::exit(2);
        };
        match field.as_str() {
            "kg" => n.kg = *v,
            "cores" => n.cores = *v,
            "growth" => n.growth = *v,
            "max" => n.max = *v as u32,
            "core_n" => n.core_n = *v as u32,
            f => {
                if let Some(m) = n.mul.get_mut(f) {
                    *m = *v;
                } else if let Some(m) = n.add.get_mut(f) {
                    *m = *v;
                } else {
                    eprintln!("playthrough: --node {key}: no field {f}");
                    std::process::exit(2);
                }
            }
        }
    }
    if !a.calibrate.is_empty() {
        calibrate(&mut p, &a);
        return;
    }
    for r in p.research.iter_mut() {
        r.e *= a.research_cost;
    }
    std::fs::create_dir_all(&a.out).ok();
    let profiles: Vec<_> = p.profile.iter().filter(|x| a.profile == "all" || a.profile.split(',').any(|n| n == x.name)).cloned().collect();
    if profiles.is_empty() {
        eprintln!("playthrough: no profile {}", a.profile);
        std::process::exit(2);
    }
    let mut all = String::new();
    let _ = writeln!(all, "Playthroughs: data {}, max {} h, reset {:?}, prices kg x{} cores x{} stage x{}, run tree x{}, research {:?}, lottery {:?}, sets {:?}, nodes {:?}\n", a.data.display(), a.max_h, a.reset, a.price_kg, a.price_cores, a.price_stage, a.research_cost, a.research_mode, a.lottery, a.set, a.node);
    for prof in &profiles {
        let mut prof = prof.clone();
        if let Some(m) = &a.research_mode {
            prof.research = m.clone();
        }
        if let Some(m) = &a.lottery {
            prof.lottery = m.clone();
        }
        if let Some(m) = &a.meta {
            prof.meta = m.clone();
        }
        let prof = &prof;
        let player = match Player::from_profile(prof) {
            Ok(x) => x,
            Err(e) => {
                eprintln!("playthrough: {e}");
                std::process::exit(2);
            }
        };
        for seed in 1..=a.seeds {
            let wall = std::time::Instant::now();
            let mut pt = Playthrough::new(&p, player.clone(), seed, a.reset);
            pt.price_kg = a.price_kg;
            pt.price_cores = a.price_cores;
            pt.price_stage = a.price_stage;
            pt.play(a.max_h);
            let mut csv = String::from("run,galaxy,wall_h,class,radius_m,mass_kg,pick,eta_s,core_s,game_s,home_kg,peak_x,levels,bound_energy,bound_reach,bound_mining,held_kg,frontier_kg,core_value,site_kg,luck,speed,bought\n");
            for r in &pt.rows {
                csv.push_str(&row_csv(r));
            }
            std::fs::write(a.out.join(format!("{}-{seed}.csv", prof.name)), csv).ok();
            std::fs::write(a.out.join(format!("{}-{seed}.txt", prof.name)), story(&p, &pt)).ok();
            let line = summary_line(&p, &pt.summary);
            if !a.quiet {
                println!("{line}   ({:.1} s)", wall.elapsed().as_secs_f64());
            }
            let _ = writeln!(all, "{line}");
        }
    }
    std::fs::write(a.out.join("summary.txt"), &all).ok();
}

/// A full-simulation run to compare against: its body and the meta nodes bought before it.
struct Real {
    name: String,
    body: dft_sim::progression::Body,
    owned: std::collections::BTreeMap<String, u32>,
    core_s: Option<f64>,
}

/// The ladder's runs.csv files as model inputs. A body's hardness by its kind (the model's
/// reading); bought names matched to the model's nodes by name, levels counted.
fn reals(p: &Progression, files: &[PathBuf]) -> Vec<Real> {
    let mut out = Vec::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(f) else {
            eprintln!("calibrate: can't read {}", f.display());
            continue;
        };
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next().unwrap_or("").split(',').collect();
        let col = |n: &str| head.iter().position(|h| *h == n);
        let (ci, ri, ki, kti, coi, bi) = (col("kind").unwrap(), col("radius_m").unwrap(), col("body_kt").unwrap(), col("body_kt").unwrap(), col("core_min").unwrap(), col("bought").unwrap());
        let _ = ki;
        let mut owned = std::collections::BTreeMap::new();
        for line in lines {
            let cells = split_csv(line);
            let kind = cells[ci].as_str();
            let r: f64 = cells[ri].parse().unwrap_or(0.0);
            let kt: f64 = cells[kti].parse().unwrap_or(0.0);
            let hard = match kind {
                "Metal-rich" => 2.0,
                "Stony shard" => 1.5,
                "Carbon-rich" => 1.2,
                "Comet nucleus" => 2.0,
                _ => 1.0,
            };
            let rho = kt * 1e6 / (std::f64::consts::PI * r * r);
            let class = if r < 120.0 { "pebble" } else { "asteroid" };
            let core_s = cells[coi].parse::<f64>().ok().map(|m| m * 60.0);
            out.push(Real { name: format!("{} run {}", f.display(), cells[0]), body: dft_sim::progression::Body { class: class.into(), radius_m: r, rho, hard, win: false }, owned: owned.clone(), core_s });
            for b in cells[bi].split(';').map(|x| x.trim()).filter(|x| !x.is_empty()) {
                let name = b.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ').to_uppercase();
                if let Some(n) = p.node.iter().find(|n| n.name.to_uppercase() == name) {
                    *owned.entry(n.key.clone()).or_insert(0) += 1;
                }
            }
        }
    }
    out
}

fn split_csv(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut q = false;
    for ch in line.chars() {
        match ch {
            '"' => q = !q,
            ',' if !q => out.push(String::new()),
            c => out.last_mut().unwrap().push(c),
        }
    }
    out
}

/// The model's core times against the full simulation's: the mean squared log error (a run
/// not taken in the hour counts as 60 min against 60+).
fn score(p: &Progression, rs: &[Real], print: bool) -> f64 {
    let mut err: f64 = 0.0;
    let mut n: f64 = 0.0;
    for r in rs {
        let mut s = p.base.clone();
        for node in &p.node {
            s.apply(node, r.owned.get(&node.key).copied().unwrap_or(0));
        }
        let owned: std::collections::BTreeSet<String> = r.owned.keys().cloned().collect();
        let m = dft_sim::progression::run::play(p, &s, &owned, &r.body, dft_sim::progression::run::ResearchMode::Even);
        let real = r.core_s.unwrap_or(3600.0).min(3600.0);
        let model = m.core_s.unwrap_or(7200.0).min(3600.0);
        let e = (model / real).ln();
        err += e * e;
        n += 1.0;
        if print {
            println!("{:<34} r {:>6.0} m {:>10}  hard {:.1}  real {:>9}  model {:>9}  ({:+.0}%)  peak {}", r.name, r.body.radius_m, kg(r.body.mass()), r.body.hard, r.core_s.map_or("-".into(), mins), m.core_s.map_or("-".into(), mins), (model / real - 1.0) * 100.0, kg(m.peak_x));
        }
    }
    err / n.max(1.0)
}

fn calibrate(p: &mut Progression, a: &Args) {
    let rs = reals(p, &a.calibrate);
    if a.fit {
        // Coordinate search over the base numbers that shape a run, each by factors.
        let knobs = ["y", "e_kg", "power", "loss", "cache"];
        let mut best = score(p, &rs, false);
        println!("start: {best:.4}");
        for round in 0..6 {
            for k in knobs {
                for f in [0.8, 0.9, 1.11, 1.25] {
                    let old = p.base.get(k).unwrap();
                    *p.base.get_mut(k).unwrap() = old * f;
                    let e = score(p, &rs, false);
                    if e < best - 1e-6 {
                        best = e;
                    } else {
                        *p.base.get_mut(k).unwrap() = old;
                    }
                }
            }
            println!("round {round}: {best:.4}  {}", knobs.iter().map(|k| format!("{k}={:.4e}", p.base.get(k).unwrap())).collect::<Vec<_>>().join(" "));
        }
    }
    let e = score(p, &rs, true);
    println!("mean squared log error {e:.4} (rms {:.0}%)", (e.sqrt().exp() - 1.0) * 100.0);
}
