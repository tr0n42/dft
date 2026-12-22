//! Tutorial 0, the first meal (Benjamin, 22 Dec 2026): a 100 m rubble asteroid with an iron
//! core, a furnace ship for power, cargo ships for storage, the run tree driven by weights only,
//! won when the core is harvested. data/scenarios/tutorial-0.toml, data/bodies/tutorial-0-100m.toml.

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
    let planet = dft_sim::load_body(&data(), "tutorial-0-100m").unwrap();
    Sim::new(World::new(planet), eco(options))
}

#[test]
fn the_body_has_an_iron_core_and_names_its_scenario() {
    let p = dft_sim::load_body(&data(), "tutorial-0-100m").unwrap();
    let c = p.core.clone().expect("a core");
    assert_eq!(c.name, "Iron core");
    assert!(c.radius_m > 6.0 && c.radius_m < 10.0, "radius {}", c.radius_m);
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
    assert!(s.furnace.made_e > 500.0, "the furnace made only {:.0} E in three minutes", s.furnace.made_e);
    assert!(s.harvesters_alive() > 8, "the swarm did not grow: {} cutters", s.harvesters_alive());
    assert_eq!(s.crushed, 0, "cutters crushed: the body slid as one chunk (bodies.rs)");
}

#[test]
fn the_recommended_plan_harvests_the_core_in_about_half_an_hour() {
    let mut s = sim(&["recommended"]);
    s.run(50.0 * 60.0);
    let p = s.prize_view().unwrap();
    let t = p.harvested_at.expect("the core was not harvested in 50 minutes");
    println!("core harvested at {:.1} min, research done {:?}, cargo ships {}", t / 60.0, s.research.at, s.cargo_ships.len());
    assert!(t > 20.0 * 60.0 && t < 36.0 * 60.0, "harvested at {:.1} min", t / 60.0);
    assert_eq!(s.launched_at, Some(t), "the run ends when the core is harvested");
    assert!(s.research.done.len() >= 6, "research did little: {:?}", s.research.at);
    assert!(s.cargo_ships.len() >= 2, "the holds never grew");
}

#[test]
fn weights_set_by_hand_steer_research() {
    let mut s = sim(&["even"]);
    s.set_research_weights(&[0.0, 0.0, 0.0, 1.0]);
    s.run(600.0);
    let at = &s.research.at;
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
    let planet = std::sync::Arc::new(dft_sim::load_body(&data(), "tutorial-0-100m").unwrap());
    let l = Sim::read_save(&mut dft_sim::save::R(&o.0, 0), planet, eco(&["recommended"])).unwrap();
    assert_eq!(l.research, a.research, "the run tree changed in the save");
    assert_eq!(l.cargo_ships, a.cargo_ships);
    assert_eq!(l.prize.as_ref().map(|p| p.left), a.prize.as_ref().map(|p| p.left));
    assert_eq!(l.furnace.burnt_kg, a.furnace.burnt_kg);
}
