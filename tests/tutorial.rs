//! Tutorial 0, the first meal (Benjamin, 22 Dec 2026): a 100 m rubble asteroid with an iron
//! core, a furnace ship for power, cargo ships for storage, the run tree driven by weights only,
//! won when the core is harvested. data/scenarios/tutorial-0.toml, data/bodies/tutorial-0-1km.toml.

use dft_sim::economy::Economy;
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::Path;

fn data() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn eco(options: &[&str]) -> Economy {
    Economy::load_scenario(&data().join("economy.toml").to_string_lossy(), &data().join("scenarios/tutorial-0.toml").to_string_lossy(), options).unwrap()
}

fn sim(options: &[&str]) -> Sim {
    let planet = dft_sim::load_body(&data(), "tutorial-0-1km").unwrap();
    Sim::new(World::new(planet), eco(options))
}

#[test]
fn the_body_has_an_iron_core_and_names_its_scenario() {
    let p = dft_sim::load_body(&data(), "tutorial-0-1km").unwrap();
    let c = p.core.clone().expect("a core");
    assert_eq!(c.name, "Iron core");
    assert!(c.radius_m > 16.0 && c.radius_m < 24.0, "radius {}", c.radius_m);
    assert_eq!(p.spec.scenario.as_deref(), Some("tutorial-0"));
    // Its middle is the core's material.
    assert!(["iron-nickel", "troilite"].contains(&p.mats.get(p.material(0, 0)).name.as_str()));
    // The ladder climbs: iron least valuable, named after its materials.
    let l = dft_sim::cores::ladder();
    assert_eq!(l[0].name, "Iron");
    assert!(l.windows(2).all(|w| w[1].value_per_t > w[0].value_per_t));
}

#[test]
fn the_furnace_powers_the_swarm_and_no_accumulator_falls() {
    let mut s = sim(&["even"]);
    s.run(180.0);
    assert!(s.accumulator_views().is_empty(), "an Accumulator fell on a body too small for one");
    assert!(s.furnace.made_e > 50_000.0, "the furnace made only {:.0} E in three minutes", s.furnace.made_e);
    assert!(s.harvesters_alive() > 200, "the swarm did not grow: {} cutters", s.harvesters_alive());
    assert_eq!(s.crushed, 0, "cutters crushed: the body slid as one chunk (bodies.rs)");
}

#[test]
fn the_recommended_plan_harvests_the_core_in_about_half_an_hour() {
    let mut s = sim(&["recommended"]);
    s.run(60.0 * 60.0);
    let p = s.prize_view().unwrap();
    let t = p.harvested_at.expect("the core was not harvested in an hour");
    println!("core harvested at {:.1} min, research done {:?}, ships broken down {}", t / 60.0, s.research.at, s.exit.to_scrap);
    assert!(t > 22.0 * 60.0 && t < 38.0 * 60.0, "harvested at {:.1} min", t / 60.0);
    let gone = s.launched_at.expect("the swarm never left");
    assert!(gone > t && gone < t + 360.0, "the exit took {:.0} s", gone - t);
    assert!(s.research.done.len() >= 6, "research did little: {:?}", s.research.at);
    assert!(s.exit.to_scrap >= 3, "the holds never grew: {} ships to break down", s.exit.to_scrap);
}

#[test]
fn weights_set_by_hand_steer_research() {
    let mut s = sim(&["even"]);
    s.set_research_weights(&[0.0, 0.0, 0.0, 1.0]);
    s.run(420.0);
    let at: Vec<usize> = s.research.at.iter().map(|a| a.iter().sum()).collect();
    assert!(at[3] >= 2 && at[0] == 0 && at[1] == 0 && at[2] == 0, "research went elsewhere: {at:?}");
    assert!(s.rmult("furnace.burn") > 1.0, "the energy branch's upgrade did nothing");
}

#[test]
fn a_tutorial_survives_a_save_and_repeats_exactly() {
    let mut a = sim(&["recommended"]);
    let mut b = sim(&["recommended"]);
    a.run(400.0);
    b.run(400.0);
    assert_eq!(a.state_hash(), b.state_hash(), "the same start ran differently");
    let mut o = dft_sim::save::W::default();
    a.write_save(&mut o);
    let planet = std::sync::Arc::new(dft_sim::load_body(&data(), "tutorial-0-1km").unwrap());
    let l = Sim::read_save(&mut dft_sim::save::R(&o.0, 0), planet, eco(&["recommended"])).unwrap();
    assert_eq!(l.research, a.research, "the run tree changed in the save");
    assert_eq!(l.cargo_ships, a.cargo_ships);
    assert_eq!(l.prize.as_ref().map(|p| p.left), a.prize.as_ref().map(|p| p.left));
    assert_eq!(l.furnace.burnt_kg, a.furnace.burnt_kg);
}

#[test]
fn the_exit_brings_everything_home_and_leaves() {
    // Benjamin, 22 Dec: "Once the core is harvested, all cutters return to the swarm, adding their
    // mass to the mass total. haulers do the same. Once all ships are deconstructed ... the swarm
    // files out ... energy is just lost".
    let mut s = sim(&["recommended"]);
    s.run(60.0 * 60.0);
    let e = s.exit_view();
    assert_eq!(e.phase, 4, "the swarm did not leave");
    assert_eq!(s.harvesters_alive(), 0, "cutters left behind");
    assert!(s.haulers.iter().all(|h| !h.alive), "haulers left behind");
    assert!(s.cargo_ships.is_empty() && s.store.ships.is_empty(), "ships left behind");
    assert!(s.fuel_bunker.iter().sum::<f64>() < 1e-6, "fuel left in the furnace ship");
    assert!(e.recovered_kg > 1000.0, "nothing came back: {:.0} kg", e.recovered_kg);
    assert!(e.haul_kg > 1.5e9 && (e.haul_kg - s.mass).abs() < 1.0, "the haul: {:.0} kg, mass {:.0}", e.haul_kg, s.mass);
    assert_eq!(s.energy, 0.0, "the energy is spent on the way home");
    // It flew out: its arc drawn in and far up.
    assert!(s.mother.half <= s.eco.exit.arc + 1e-9 && s.mother.radius > 4000.0, "half {:.3} radius {:.0}", s.mother.half, s.mother.radius);
    // The mass books still balance.
    let expect = s.delivered_credited + s.recovered_mass - s.spent_mass;
    assert!((s.mass - expect).abs() < 1e-6 * s.delivered_credited.max(1.0), "mass books: {} vs {expect}", s.mass);
    // The run's report for the master swarm's book: the haul in kilograms (credited less the
    // multipliers' bonus), the mother swarm's grown body with it, and no more matter than was
    // gathered plus what the starter swarm brought (the accuracy critic, 23 Dec).
    let r = s.run_report();
    assert_eq!(s.mother.grown_kg, 0.0);
    assert!((r.haul_kg + r.bonus_kg - s.exit.haul_kg).abs() < 1.0, "haul {} + bonus {} vs credited {}", r.haul_kg, r.bonus_kg, s.exit.haul_kg);
    let gathered: f64 = r.materials.values().sum();
    let starter = dft_sim::master::starter_kg(&s.eco);
    // (Within 1%: credit is turned back into kilograms by the share of bonus over everything mined,
    // not load by load; on this run it comes out 0.12% over.)
    assert!(r.haul_kg <= (gathered + starter) * 1.01, "haul {:.0} kg over gathered {gathered:.0} + starter {starter:.0}", r.haul_kg);
    assert!(r.haul_kg > 0.5 * gathered, "haul {:.0} kg, gathered {gathered:.0}", r.haul_kg);
}

// (The master swarm's book: tests/campaign.rs.)
