//! blastcmp: a check that a change leaves blasts among cutters exactly as
//! they were (the code review of 14 Dec 2026). Grows a swarm on the
//! tutorial body, then sets off eight blasts among its cutters a few
//! seconds apart and prints, every 5 s, the cutters' deaths, the ground
//! still waiting to be thrown and the world's fingerprint. Run it on two
//! builds and compare the lines.
//!
//! cargo run --release --bin blastcmp     (SLOTS=0: the flown cutters)
//!
//! BIG=<kt>: instead, one blast that big among them, buried 15 m, and the
//! 90 s after it step by step: every 5 s the longest step (ms), the heat
//! pass's parts (gathering, heat, the cell pass: ms over the 5 s), settling
//! (ms over the 5 s, and its longest) and the fingerprint.
use dft_sim::economy::Economy;
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::Path;

fn main() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let mut e = Economy::load_flown(&data.join("economy.toml").to_string_lossy()).unwrap();
    e.units.slot_cutters = std::env::var("SLOTS").as_deref() != Ok("0");
    let mut s = Sim::new(World::new(dft_sim::load_body(&data, "tutorial-1-2km").unwrap()), e);
    s.free_drones = Some(20_000);
    s.run(420.0);
    let mut pts = Vec::new();
    s.hub_points(&mut pts);
    let n = pts.len() / 3;
    println!("t {:.0}: {} slots, {} drones, {} deaths, fingerprint {:016x}", s.time(), s.slot_count(), s.drone_count(), s.deaths, s.state_hash());
    let t0 = s.time();
    if let Some(kt) = std::env::var("BIG").ok().and_then(|v| v.parse::<f64>().ok()) {
        let at = (pts[0] as f64, pts[1] as f64);
        s.test_blast_at(at, kt, 15.0, false);
        let (mut sp, mut st) = (s.sandbox.stats.prof, s.settle_prof);
        let mut longest = 0.0f64;
        let mut all_longest = 0.0f64;
        let mut next = t0 + 5.0;
        while s.time() < t0 + 90.0 {
            let c = std::time::Instant::now();
            let (p0, p2, pu, pb) = (s.prof, s.prof2, s.unit_prof, s.bodies.prof);
            s.step();
            let ms = c.elapsed().as_secs_f64() * 1000.0;
            // SLOWSTEP=<ms>: each step longer, with its timers' shares (ms).
            if std::env::var("SLOWSTEP").ok().and_then(|v| v.parse::<f64>().ok()).is_some_and(|m| ms > m) {
                let d = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| format!("{:.0}", (x - y) * 1e3)).collect::<Vec<_>>().join(" ");
                println!("slow step at +{:.1} s: {ms:.0} ms; prof [{}]; prof2 [{}]; units [{}]; bodies [{}] (slabs, drops, ground, physics); {} bodies, {} drops hopping", s.time() - t0, d(&s.prof, &p0), d(&s.prof2, &p2), d(&s.unit_prof, &pu), d(&s.bodies.prof, &pb), s.bodies.count(), s.bodies.hopping());
            }
            longest = longest.max(ms);
            all_longest = all_longest.max(ms);
            if s.time() >= next {
                let (p, q) = (s.sandbox.stats.prof, s.settle_prof);
                println!(
                    "+{:>3.0} s: longest step {:.0} ms; heat pass gather {:.0}, heat {:.0}, cells {:.0} ms; settling {:.0} ms (longest {:.0}); fingerprint {:016x}",
                    s.time() - t0,
                    longest,
                    (p[0] - sp[0]) * 1e3,
                    (p[1] - sp[1]) * 1e3,
                    (p[2] - sp[2]) * 1e3,
                    (q[0] - st[0]) * 1e3,
                    q[1] * 1e3,
                    s.state_hash()
                );
                (sp, st, longest) = (p, q, 0.0);
                s.settle_prof[1] = 0.0;
                next += 5.0;
            }
        }
        s.finish_blasts();
        println!("done: longest step {:.0} ms, fingerprint {:016x}", all_longest, s.state_hash());
        return;
    }
    for k in 0..8usize {
        let h = (k * 7919) % n.max(1);
        let at = (pts[h * 3] as f64, pts[h * 3 + 1] as f64);
        let kt = [1.0, 5.0, 10.0, 2.0, 20.0, 1.0, 50.0, 5.0][k];
        s.test_blast_at(at, kt, if k % 2 == 0 { 0.0 } else { 15.0 }, k % 3 == 0);
        s.run(t0 + 3.0 * (k + 1) as f64);
    }
    for j in 1..=18 {
        s.run(t0 + 24.0 + 5.0 * j as f64);
        println!("+{:>3.0} s: {} slots, {} drones, {} deaths, {} pieces to throw, fingerprint {:016x}", s.time() - t0, s.slot_count(), s.drone_count(), s.deaths, s.ejecta_pending(), s.state_hash());
    }
    s.finish_blasts();
    println!("done: fingerprint {:016x}", s.state_hash());
}
