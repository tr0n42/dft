//! A game's recording replayed without the game (src/replay.rs), checked
//! against the game's state hashes (run by hand:
//!   cargo test --release --test replay -- --ignored --nocapture replay
//! with REPLAY=<file> (default logs/film.dftrec, what the last film saved)
//! and REPLAY_S=<game seconds> to stop sooner).
use dft_sim::replay::Replay;
use std::path::Path;

#[test]
#[ignore]
fn replay() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var("REPLAY").map(Into::into).unwrap_or_else(|_| root.join("logs").join("film.dftrec"));
    // (As many threads as the game gives the simulation: REPLAY_THREADS
    // to try another count.)
    let threads = match std::env::var("REPLAY_THREADS").ok().and_then(|v| v.parse::<usize>().ok()) {
        Some(n) => {
            let _ = rayon::ThreadPoolBuilder::new().num_threads(n).build_global();
            rayon::current_num_threads()
        }
        None => dft_sim::use_sim_threads(),
    };
    eprintln!("{threads} threads");
    let r = Replay::load(&path).unwrap();
    let mut s = r.start(&root.join("data")).unwrap();
    // (REPLAY_TRACK=1: the screen's records of moves kept, as in the game.)
    if std::env::var_os("REPLAY_TRACK").is_some() {
        s.world.track = Some(Default::default());
        s.leg_track = Some(Default::default());
    }
    let to = std::env::var("REPLAY_S").ok().and_then(|v| v.parse::<f64>().ok()).map_or(r.until, |t| s.ticks(t));
    eprintln!("replaying {} ({}, {} inputs, {} hashes, {} paced answers) to tick {to} of {}", path.display(), r.source.name, r.inputs.len(), r.hashes.len(), r.pace.runs.iter().map(|x| x.1 as u64).sum::<u64>(), r.until);
    let t0 = std::time::Instant::now();
    // (With the state's parts kept every tick: the first tick, and which
    // parts, that differ.)
    // (REPLAY_PROFILE=x,y: the ground's height change every 4 m, 200 m
    // either side of there, from the start to the end.)
    let profile = std::env::var("REPLAY_PROFILE").ok().and_then(|v| {
        let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        (p.len() == 2).then(|| (p[0], p[1]))
    });
    // (REPLAY_STEP: metres between places, 4 by default.)
    let step: f64 = std::env::var("REPLAY_STEP").ok().and_then(|v| v.parse().ok()).unwrap_or(4.0);
    let tops = |s: &dft_sim::swarm::Sim, at: (f64, f64)| -> Vec<f64> {
        let r0 = at.0.hypot(at.1);
        let a0 = at.1.atan2(at.0);
        (-50..=50)
            .map(|i| {
                let a = a0 + i as f64 * step / r0;
                let (ux, uy) = (a.cos(), a.sin());
                let mut t = r0 + 900.0;
                let open = |t: f64| {
                    let m = s.world.material((ux * t).floor() as i64, (uy * t).floor() as i64);
                    m == dft_sim::materials::VACUUM || s.world.planet.mats.get(m).name.starts_with("flora")
                };
                while t > r0 - 600.0 && open(t) {
                    t -= 0.5;
                }
                t
            })
            .collect()
    };
    let before = profile.map(|at| tops(&s, at));
    let mut first: Option<(u64, Vec<String>)> = None;
    let off = r.run_to(&mut s, to, |s| {
        if first.is_none() {
            if let Some(p) = r.parts_off(s).filter(|p| !p.is_empty()) {
                first = Some((s.tick(), p));
            }
        }
    });
    // (REPLAY_COLUMN=x,y: the ground straight up from there at the end:
    // see `Sim::column_report`.)
    if let Some(at) = std::env::var("REPLAY_COLUMN").ok().and_then(|v| {
        let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        (p.len() == 2).then(|| (p[0], p[1]))
    }) {
        eprintln!("column at tick {}:{}", s.tick(), s.column_report(at));
    }
    if let (Some(at), Some(b)) = (profile, &before) {
        let a = tops(&s, at);
        let line: Vec<String> = (-50..=50).zip(b.iter().zip(&a)).map(|(i, (b, a))| format!("{:.0}:{:+.0}", i as f64 * step, a - b)).collect();
        eprintln!("height change at {:.1} s (m by m along): {}", s.time(), line.join(" "));
    }
    if let Some((t, p)) = &first {
        eprintln!("first parted at tick {t}: {}", p.join(", "));
    }
    eprintln!("ran {} ticks in {:.1} s; clock's answers {}", s.tick(), t0.elapsed().as_secs_f64(), if s.pace_ran_out() { "ran out" } else { "all used" });
    match off {
        None => eprintln!("matches the game at every hash"),
        Some(t) => panic!("differs from the game from tick {t} ({:.1} game s) on", t as f64 * s.eco.tick_s),
    }
}

/// The film's inputs run in the simulation alone, recorded, and that
/// recording replayed: whether the simulation matches itself (run by hand,
/// as `replay`). Twice over, with no game, it should.
#[test]
#[ignore]
fn self_replay() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let _ = dft_sim::use_sim_threads();
    let path = std::env::var("REPLAY").map(Into::into).unwrap_or_else(|_| root.join("logs").join("film.dftrec"));
    let r = Replay::load(&path).unwrap();
    let (planet, eco) = dft_sim::replay::build_planet(&root.join("data"), &r.source).unwrap();
    let mut s = dft_sim::swarm::Sim::new(dft_sim::world::World::shared(std::sync::Arc::new(planet)), eco);
    s.start_recording(r.source.clone());
    let plain = Replay { hashes: Vec::new(), pace: Default::default(), ..r.clone() };
    let to = std::env::var("REPLAY_S").ok().and_then(|v| v.parse::<f64>().ok()).map_or(r.until, |t| s.ticks(t));
    plain.run_to(&mut s, to, |_| {});
    let again = Replay::parse(&s.recording_text().unwrap()).unwrap();
    let mut s2 = again.start(&root.join("data")).unwrap();
    let off = again.run_to(&mut s2, to, |_| {});
    eprintln!("self-replay of {to} ticks: clock's answers {}; {}", if s2.pace_ran_out() { "ran out" } else { "all used" }, off.map_or("matches".into(), |t| format!("differs from tick {t}")));
    assert!(off.is_none());
}
