//! targets: the survey array's offers, and the runs that calibrate its time estimate (Benjamin,
//! 23 Dec 2026: "an estimated time to completion (accuracy upgradable)").
//!
//!   targets [--seed N] [--offers K] [--survey L]
//!       print K offers (one per expedition) of a playthrough seeded N, surveyed at level L.
//!   targets --calibrate N [--seed S] [--jobs J] [--out out/targets-calibration.csv]
//!       draw N bodies from offers, play each headless with the starter swarm on even shares until
//!       its core is harvested, and write: kind, size, core, the work, the model's estimate and
//!       the real time (appended to the csv). `--fit` then fits the estimate's a, b, c to the csv
//!       and says how often each survey band holds the real time.
//!   targets --body-text N
//!       print the body file of the first card of offer N.

use dft_sim::master::{Campaign, Master, RunRecord};
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::{Path, PathBuf};

fn arg(args: &[String], k: &str) -> Option<String> {
    args.iter().position(|a| a == k).and_then(|i| args.get(i + 1).cloned())
}

fn mins(s: f64) -> String {
    format!("{}:{:02}", (s / 60.0) as u64, (s % 60.0) as u64)
}

/// A playthrough's book as it would stand after `k` expeditions (for drawing the k-th offer).
fn master_at(camp: &Campaign, seed: u64, k: usize, survey: u32) -> Master {
    let mut m = Master::new(seed, camp);
    for _ in 0..k {
        m.run.push(RunRecord::default());
    }
    if survey > 0 {
        m.levels.insert("survey".into(), survey);
    }
    m
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let camp = Campaign::load(&data).unwrap();
    let mats = dft_sim::materials::MaterialTable::load(&data.join("materials.toml").to_string_lossy()).unwrap();
    let seed: u64 = arg(&args, "--seed").and_then(|s| s.parse().ok()).unwrap_or(12345);
    if args.iter().any(|a| a == "--check") {
        check(&data, &camp, &mats, seed, &PathBuf::from(arg(&args, "--out").unwrap_or("out/targets-calibration.csv".into())));
        return;
    }
    if args.iter().any(|a| a == "--fit") {
        fit(&camp, &PathBuf::from(arg(&args, "--out").unwrap_or("out/targets-calibration.csv".into())));
        return;
    }
    if let Some(n) = arg(&args, "--body-text").and_then(|s| s.parse::<usize>().ok()) {
        let m = master_at(&camp, seed, n, 0);
        let eco = dft_sim::targets::starter_economy(&data, &camp, &m).unwrap();
        let o = dft_sim::targets::offer(&camp, &eco, &mats, &m).unwrap();
        println!("{}", dft_sim::targets::body_text(&camp, &o[0].target).unwrap());
        return;
    }
    if let Some(n) = arg(&args, "--calibrate").and_then(|s| s.parse::<usize>().ok()) {
        let radius = arg(&args, "--radius").and_then(|s| s.split_once(',').and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?))));
        let kind = arg(&args, "--kind");
        let brood: u32 = arg(&args, "--brood").and_then(|s| s.parse().ok()).unwrap_or(0);
        let from: usize = arg(&args, "--from").and_then(|s| s.parse().ok()).unwrap_or(0);
        calibrate(&data, &camp, &mats, seed, n, arg(&args, "--jobs").and_then(|s| s.parse().ok()).unwrap_or(3), &PathBuf::from(arg(&args, "--out").unwrap_or("out/targets-calibration.csv".into())), Draw { radius, kind, brood, from });
        return;
    }
    let offers: usize = arg(&args, "--offers").and_then(|s| s.parse().ok()).unwrap_or(4);
    let survey: u32 = arg(&args, "--survey").and_then(|s| s.parse().ok()).unwrap_or(0);
    for k in 0..offers {
        let m = master_at(&camp, seed, k, survey);
        let eco = dft_sim::targets::starter_economy(&data, &camp, &m).unwrap();
        let t = std::time::Instant::now();
        let o = dft_sim::targets::offer(&camp, &eco, &mats, &m).unwrap();
        let (y, d, _) = m.date();
        println!("offer {k} (stardate {y}.{d:03}; drawn in {:.2} s, survey level {survey}):", t.elapsed().as_secs_f64());
        for x in &o {
            let t = &x.target;
            let els: Vec<String> = x.survey.elements.iter().map(|e| format!("{}{} {:.2}%", e.symbol, if e.sure { "" } else { "?" }, e.share * 100.0)).collect();
            println!(
                "  {:<10} {:<14} r {:>4.0} m  {:.3} LY  core {} r {:.0} m  eta {}-{}-{} (model {})  grade {:<3}  {}",
                t.name,
                t.kind,
                t.radius_m,
                t.ly,
                dft_sim::cores::ladder()[t.core_tier as usize].name,
                t.core_radius_m,
                mins(t.eta_s.0),
                mins(t.eta_s.1),
                mins(t.eta_s.2),
                mins(x.model_eta_s),
                t.grade,
                els.join(", ")
            );
        }
    }
}

/// What to draw for calibration: a size range (m), one kind, a Brood level, the first index.
struct Draw {
    radius: Option<(f64, f64)>,
    kind: Option<String>,
    brood: u32,
    from: usize,
}

/// Play one target headless to its core with even shares: the core's time (s), or None by the limit.
fn play(data: &Path, camp: &Campaign, t: &dft_sim::master::Target, limit_min: f64, meta: &str) -> Result<(Option<f64>, f64), String> {
    let text = dft_sim::targets::body_text(camp, t)?;
    let economy = if meta.is_empty() { vec![] } else { vec![("meta".to_string(), meta.to_string())] };
    let src = dft_sim::replay::BodySource { name: t.name.clone(), text, seed: t.seed, glamour: 0.4, economy };
    let (planet, eco) = dft_sim::replay::build_planet(data, &src)?;
    let mut sim = Sim::new(World::new(planet), eco);
    let mut m = 0.0;
    while m < limit_min {
        m += 1.0;
        sim.run(m * 60.0);
        if let Some(h) = sim.prize_view().and_then(|p| p.harvested_at) {
            return Ok((Some(h), sim.consumed_share()));
        }
    }
    Ok((None, sim.consumed_share()))
}

fn calibrate(data: &Path, camp: &Campaign, mats: &dft_sim::materials::MaterialTable, seed: u64, n: usize, jobs: usize, out: &Path, dr: Draw) {
    // Bodies of every kind in turn, sizes and cores as offers draw them.
    let mut m = master_at(camp, seed, 0, 0);
    if dr.brood > 0 {
        m.levels.insert("brood".into(), dr.brood);
    }
    let meta = m.economy_overlay(camp);
    let eco = dft_sim::targets::starter_economy(data, camp, &master_at(camp, seed, 0, 0)).unwrap();
    let mut todo = Vec::new();
    for i in dr.from..dr.from + n {
        let mut t = dft_sim::targets::draw_any(camp, seed, i);
        if let Some(k) = &dr.kind {
            t.kind = k.clone();
        }
        if let Some((lo, hi)) = dr.radius {
            let k = (lo + (hi - lo) * dft_sim::noise::unit(dft_sim::noise::hash(seed, i as i64, 9, 0xCA1))) / t.radius_m;
            t.radius_m = (t.radius_m * k).round();
            t.core_radius_m = (t.core_radius_m * k).round().max(8.0);
        }
        let p = dft_sim::targets::build(camp, mats, &t).unwrap();
        let (w, c) = dft_sim::targets::terms(&eco, &p);
        let s0 = dft_sim::targets::survey(camp, &eco, &master_at(camp, seed, 0, 0), &t, &p).eta_s.1;
        let s5 = dft_sim::targets::survey(camp, &eco, &master_at(camp, seed, 0, 5), &t, &p).eta_s.1;
        todo.push((t, w, c, s0, s5));
    }
    if let Some(d) = out.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if !out.exists() {
        std::fs::write(out, "name,kind,radius_m,core_tier,core_r,ly,work,core_term,survey0_s,survey5_s,real_s,eaten\n").unwrap();
    }
    let todo = std::sync::Arc::new(std::sync::Mutex::new(todo.into_iter().enumerate().collect::<Vec<_>>()));
    let lock = std::sync::Arc::new(std::sync::Mutex::new(()));
    let mut hs = Vec::new();
    for _ in 0..jobs {
        let (todo, lock, data, camp, out, meta) = (todo.clone(), lock.clone(), data.to_path_buf(), camp.clone(), out.to_path_buf(), meta.clone());
        hs.push(std::thread::spawn(move || loop {
            let Some((i, (t, w, c, s0, s5))) = todo.lock().unwrap().pop() else { break };
            let model = camp.eta.a * w.max(1.0).powf(camp.eta.b) + camp.eta.c * c;
            let start = std::time::Instant::now();
            let r = play(&data, &camp, &t, 150.0, &meta);
            let _g = lock.lock().unwrap();
            match r {
                Ok((real, eaten)) => {
                    let line = format!("{},{},{:.0},{},{:.0},{:.3},{:.0},{:.1},{:.0},{:.0},{},{:.3},{}\n", t.name, t.kind, t.radius_m, t.core_tier, t.core_radius_m, t.ly, w, c, s0, s5, real.map_or("".into(), |r| format!("{r:.0}")), eaten, t.seed);
                    use std::io::Write;
                    std::fs::OpenOptions::new().append(true).open(&out).unwrap().write_all(line.as_bytes()).unwrap();
                    println!("#{i} {} {} r {:.0} core {} r {:.0}: model {} real {} ({:.0} s to run)", t.name, t.kind, t.radius_m, t.core_tier, t.core_radius_m, mins(model), real.map_or("not by 150 min".into(), mins), start.elapsed().as_secs_f64());
                }
                Err(e) => println!("#{i} {}: {e}", t.name),
            }
        }));
    }
    for h in hs {
        let _ = h.join();
    }
}

/// Fit a, b, c of the estimate to the calibration runs (a grid over b and c, a by least squares
/// on log time), and say how often each survey band holds the real time.
fn fit(camp: &Campaign, path: &Path) {
    let text = std::fs::read_to_string(path).unwrap();
    let mut rows = Vec::new();
    for l in text.lines().skip(1) {
        let f: Vec<&str> = l.split(',').collect();
        if f.len() < 12 || f[10].is_empty() {
            continue;
        }
        let p = |i: usize| f[i].parse::<f64>().unwrap_or(0.0);
        // (kind, work, core term, survey 0, survey 5, real)
        rows.push((format!("{} r{:.0} c{}", f[1], p(2), f[3]), p(6), p(7), p(8), p(9), p(10)));
    }
    println!("{} runs", rows.len());
    if rows.is_empty() {
        return;
    }
    let mut best = (f64::INFINITY, 0.0, 0.0, 0.0);
    for bi in 0..=110 {
        let b = 0.3 + bi as f64 * 0.01;
        for ci in 0..=60 {
            let c = ci as f64 * 0.1;
            // a from the mean of log((real - c R D) / W^b) over the rows where it is positive.
            let la: Vec<f64> = rows.iter().map(|r| ((r.5 - c * r.2).max(1.0) / r.1.max(1.0).powf(b)).ln()).collect();
            let a = (la.iter().sum::<f64>() / la.len() as f64).exp();
            let err: f64 = rows.iter().map(|r| ((a * r.1.max(1.0).powf(b) + c * r.2) / r.5).ln().powi(2)).sum::<f64>() / rows.len() as f64;
            if err < best.0 {
                best = (err, a, b, c);
            }
        }
    }
    let (err, a, b, c) = best;
    println!("fit: a = {a:.3e}, b = {b:.2}, c = {c:.1}; rms log error {:.3} (about {:.0}%)", err.sqrt(), (err.sqrt().exp() - 1.0) * 100.0);
    let model = |r: &(String, f64, f64, f64, f64, f64)| a * r.1.max(1.0).powf(b) + c * r.2;
    let mut misses: Vec<f64> = rows.iter().map(|r| (r.5 / model(r) - 1.0).abs()).collect();
    misses.sort_by(|x, y| x.total_cmp(y));
    let q = |f: f64| misses[((misses.len() as f64 * f) as usize).min(misses.len() - 1)];
    println!("with the fit, the model misses by: median {:.0}%, 80% within {:.0}%, worst {:.0}%", q(0.5) * 100.0, q(0.8) * 100.0, misses.last().unwrap() * 100.0);
    for (lvl, col) in [(0usize, 3usize), (5, 4)] {
        let band = camp.survey.band[lvl];
        let held = rows.iter().filter(|r| {
            let mid = if col == 3 { r.3 } else { r.4 };
            r.5 >= mid * (1.0 - band) && r.5 <= mid * (1.0 + band)
        });
        println!("survey level {lvl} as the csv has it (band ±{:.0}%, the file's a, b, c): holds the real time in {} of {}", band * 100.0, held.count(), rows.len());
    }
    for r in &rows {
        println!("  {:<26} real {:>6}  fit {:>6}  ({:+.0}%)", r.0, mins(r.5), mins(model(r)), (model(r) / r.5 - 1.0) * 100.0);
    }
}

/// The calibration bodies surveyed again at every level with the data's estimate as it stands,
/// against their real times (the csv): how often each level's band holds the real time.
fn check(data: &Path, camp: &Campaign, mats: &dft_sim::materials::MaterialTable, seed: u64, path: &Path) {
    let text = std::fs::read_to_string(path).unwrap();
    // (Each body from its row: its seed in the last column, or for the first rows, which had none,
    // drawn again by name from `seed`.)
    let mut rows: Vec<(dft_sim::master::Target, f64)> = Vec::new();
    for l in text.lines().skip(1) {
        let f: Vec<&str> = l.split(',').collect();
        let Some(r) = f.get(10).and_then(|v| v.parse::<f64>().ok()) else { continue };
        let num = |i: usize| f.get(i).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
        let seed_of = f.get(12).and_then(|v| v.trim().parse::<u64>().ok()).or_else(|| (0..200).map(|i| dft_sim::targets::draw_any(camp, seed, i)).find(|t| t.name == f[0]).map(|t| t.seed));
        let Some(s) = seed_of else { continue };
        let t = dft_sim::master::Target { name: f[0].into(), kind: f[1].into(), seed: s, radius_m: num(2), core_tier: num(3) as u32, core_radius_m: num(4), ly: num(5), ..Default::default() };
        rows.push((t, r));
    }
    let m0 = master_at(camp, seed, 0, 0);
    let eco = dft_sim::targets::starter_economy(data, camp, &m0).unwrap();
    let mut held = vec![0usize; camp.survey.band.len()];
    let mut errs = vec![Vec::new(); camp.survey.band.len()];
    let mut n = 0;
    for (t, r) in &rows {
        let (t, r) = (t.clone(), *r);
        n += 1;
        let p = dft_sim::targets::build(camp, mats, &t).unwrap();
        for lvl in 0..camp.survey.band.len() {
            let s = dft_sim::targets::survey(camp, &eco, &master_at(camp, seed, 0, lvl as u32), &t, &p);
            if r >= s.eta_s.0 && r <= s.eta_s.2 {
                held[lvl] += 1;
            }
            errs[lvl].push((s.eta_s.1 / r - 1.0).abs());
        }
    }
    for lvl in 0..held.len() {
        let mut e = errs[lvl].clone();
        e.sort_by(|a, b| a.total_cmp(b));
        let q80 = e.get(((e.len() as f64 * 0.8) as usize).min(e.len().saturating_sub(1))).copied().unwrap_or(0.0);
        println!("survey level {lvl}: band ±{:.0}% holds {} of {n}; the middle misses by 80% within {:.0}%, worst {:.0}%", camp.survey.band[lvl] * 100.0, held[lvl], q80 * 100.0, e.last().unwrap_or(&0.0) * 100.0);
    }
}
