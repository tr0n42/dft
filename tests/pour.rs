//! Ground pouring (src/pour.rs): a collapse in sight lifts the loose ground
//! over the hole out of the grid to fall as runs and grains, and sets it
//! all back down. Nothing is made or lost on the way, and it all comes to
//! rest.
use dft_sim::economy::Economy;
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::Path;

fn sim() -> Sim {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let base = dft_sim::load_body(&data, "dev-planet").unwrap();
    let mut spec = base.spec.clone();
    spec.radius_m = 3000.0;
    let p = dft_sim::planet::Planet::new(spec, base.mats.clone()).unwrap();
    let eco = Economy::load_flown(&data.join("economy.toml").to_string_lossy()).unwrap();
    let mut s = Sim::new(World::new(p), eco);
    s.free_drones = Some(0);
    s
}

fn off(s: &Sim) -> f64 {
    s.world.ledger.imbalance(&s.world.remaining_kg())
}

fn air_off(s: &Sim) -> f64 {
    let mats = &s.world.planet.mats;
    let mut real = vec![0.0; s.world.ledger.aloft.len()];
    for m in s.aloft_mats() {
        real[m as usize] += mats.get(m).density;
    }
    s.world.ledger.aloft.iter().zip(&real).map(|(a, b)| (a - b).abs()).sum()
}

#[test]
fn a_collapse_in_sight_pours_and_comes_to_rest_making_and_losing_nothing() {
    let mut s = sim();
    let a = std::f64::consts::FRAC_PI_2;
    let g = s.world.planet.surface_radius(a.cos(), a.sin());
    let (x, y) = (0i64, g as i64);
    s.set_attention(Some(Some([x - 600, x + 600, y - 600, y + 300])));
    s.set_view(Some(([x - 600, x + 600, y - 600, y + 300], 1.0)));
    s.run(2.0);
    let initial: f64 = s.world.remaining_kg().iter().sum();
    let (hollow, loose) = s.test_collapse(a, 200.0, 60.0, 80.0);
    assert!(hollow > 5_000 && loose > 5_000, "{hollow} hollowed, {loose} loosened");
    let mut most = 0;
    for t in 0..300 {
        s.step();
        most = most.max(s.pour.len());
        if t % 10 == 0 {
            assert!(off(&s) < 1e-6 * initial, "tick {t}: the books are off by {} kg", off(&s));
            assert!(air_off(&s) < 1e-6 * initial, "tick {t}: the air is off by {} kg", air_off(&s));
        }
    }
    assert!(most > loose / 2, "it poured: at most {most} cells pouring of {loose} loosened");
    assert!(s.pour.len() * 1000 < loose, "all of it came to rest: {} still pouring after 30 s", s.pour.len());
    assert!(s.pour.lifted_n >= s.pour.landed_n, "{} lifted, {} landed", s.pour.lifted_n, s.pour.landed_n);
    assert!(off(&s) < 1e-6 * initial, "the books are off by {} kg", off(&s));
    assert!(air_off(&s) < 1e-6 * initial, "the air is off by {} kg", air_off(&s));
}
