//! blastcmp: a check that a change leaves blasts among cutters exactly as
//! they were (the code review of 14 Dec 2026). Grows a swarm on the
//! tutorial body, then sets off eight blasts among its cutters a few
//! seconds apart and prints, every 5 s, the cutters' deaths, the ground
//! still waiting to be thrown and the world's fingerprint. Run it on two
//! builds and compare the lines.
//!
//! cargo run --release --bin blastcmp     (SLOTS=0: the flown cutters)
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
