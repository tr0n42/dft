//! The arrival on a body (src/units/arrival.rs; Benjamin, 21 Dec 2026): the Accumulator lands
//! first and makes power into the swarm's own store, which arrives full; the swarm streams in;
//! its first cargo ship is built and loaded with the seed material, and nothing is built until
//! it is in; then its first energy storage ship is begun, empty, its first flock's cutters drop
//! and its first hauler is sent. "I want the basic setup to happen with actual material and
//! energy": the phases come in order, the seed material all reaches the stockpile less the
//! hulls, and the run repeats exactly.

use dft_sim::economy::Economy;
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::Path;

fn data() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn eco() -> Economy {
    let mut e = Economy::load(&data().join("economy.toml").to_string_lossy()).unwrap();
    e.arrival.enabled = true;
    e
}

fn planet() -> std::sync::Arc<dft_sim::planet::Planet> {
    std::sync::Arc::new(dft_sim::load_body(&data(), "tutorial-1-2km").unwrap())
}

fn sim() -> Sim {
    Sim::new(World::shared(planet()), eco())
}

#[test]
fn an_arrival_goes_in_order_with_real_material_and_energy() {
    let mut s = sim();
    let spec = s.eco.arrival.clone();
    let a = s.arrival_view();
    assert!(a.active);
    assert_eq!(a.phase, 0, "landing first");
    // The swarm's own store, full; no energy storage ships, no cutters, no haulers, nothing in
    // the stockpile.
    assert_eq!(s.energy, spec.cache_e);
    assert_eq!(s.grid.cap, spec.cache_e);
    assert!(s.store_view().ships.is_empty(), "no energy storage ship yet");
    assert_eq!(s.harvesters_alive() + s.slot_count(), 0, "no cutters yet");
    assert!(s.haulers.is_empty(), "no hauler yet");
    let held0: f64 = s.stock.kg.iter().sum();
    assert!(held0 < 1.0, "nothing in the stockpile: {held0} kg");

    let mut seen = vec![0u8];
    let mut energy_at_swarm = 0.0;
    let mut t = 1.0;
    while t < 400.0 {
        s.run(t);
        let a = s.arrival_view();
        if *seen.last().unwrap() != a.phase {
            seen.push(a.phase);
            if a.phase == 1 {
                energy_at_swarm = s.energy;
            }
        }
        // Nothing built, no hauler, no cutter till the cargo ship is loaded.
        if a.phase < 4 {
            assert_eq!(s.harvesters_alive() + s.slot_count(), 0, "a cutter before the cargo ship was loaded, at {t} s");
            assert!(s.haulers.is_empty(), "a hauler before the cargo ship was loaded, at {t} s");
            assert!(s.store_view().ships.is_empty(), "an energy storage ship before its time, at {t} s");
            assert!(s.grid.cap <= spec.cache_e + 1e-6);
        }
        if a.phase == 5 {
            break;
        }
        t += 1.0;
    }
    assert_eq!(seen, vec![0, 1, 2, 3, 4, 5], "the phases in order");
    // The Accumulator was making power from the start: the store stayed topped up (it began
    // full, so at worst it held, less upkeep there is none of yet).
    assert!(energy_at_swarm > 0.9 * spec.cache_e, "the store when the swarm came: {energy_at_swarm}");
    // The seed material all in the stockpile or spent from it: the cargo ship's and the energy
    // ship's hulls (booked as the stockpile's spending since 22 Dec) and the first builds.
    let held: f64 = s.stock.kg.iter().sum::<f64>() + s.stock_spent;
    assert!((held - spec.seed_kg).abs() < 0.01 * spec.seed_kg, "stockpile and its spending {held} kg against {} kg brought", spec.seed_kg);
    // The first energy storage ship, its tanks above the swarm's own store; the cap theirs and
    // the store's together.
    let ships = s.store_view().ships;
    assert_eq!(ships.len(), 1, "one energy storage ship");
    assert!(s.grid.cap > spec.cache_e, "the ship adds to the cap: {}", s.grid.cap);
    // The first flock's cutters down and its first hauler sent.
    assert!(s.harvesters_alive() + s.slot_count() >= s.eco.seed_swarm.start_harvesters as u64 / 2, "cutters: {}", s.harvesters_alive() + s.slot_count());
    let haulers = s.haulers.len() + s.prod.orders.len();
    assert!(haulers >= 1, "the first hauler sent");
}

#[test]
fn an_arrival_repeats_exactly() {
    let (mut a, mut b) = (sim(), sim());
    a.run(150.0);
    b.run(150.0);
    assert_eq!(a.state_hash(), b.state_hash());
}

#[test]
fn an_arrival_survives_a_save() {
    // (As the saves test holds a game: the same straight after loading, and on through the same
    // phases at the same moments: a loaded game is not continued bit for bit, arrival or none.)
    let p = planet();
    let mut a = Sim::new(World::shared(p.clone()), eco());
    a.run(70.0);
    a.finish_blasts();
    let mut o = dft_sim::save::W::default();
    a.write_save(&mut o);
    let mut b = Sim::read_save(&mut dft_sim::save::R(&o.0, 0), p, eco()).expect("load");
    assert_eq!(a.arrival_view(), b.arrival_view());
    assert_eq!(a.world.state_hash(), b.world.state_hash());
    let mut t = 71.0;
    while t < 300.0 {
        a.run(t);
        b.run(t);
        assert_eq!(a.arrival_view().phase, b.arrival_view().phase, "phase at {t} s");
        t += 1.0;
    }
    assert_eq!(b.arrival_view().phase, 5);
}
