//! The Universal Drone Replicator: the specialists are built only where
//! their skills have work, and do it (sappers blow cracked pockets in the
//! rock, tunnelers bore shafts, heat-sink bots freeze magma, foresters take
//! plants), and they survive a save.

use dft_sim::economy::Economy;
use dft_sim::production::Unit;
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::Path;

fn data() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn eco() -> Economy {
    Economy::load_flown(&data().join("economy.toml").to_string_lossy()).unwrap()
}

/// A body from data/bodies, resized (km), with life on as in the game.
fn body(name: &str, km: f64) -> dft_sim::planet::Planet {
    let text = std::fs::read_to_string(data().join("bodies").join(format!("{name}.toml"))).unwrap();
    let text = dft_sim::spec::resize_text(&text, km * 1000.0).unwrap();
    let mut spec = dft_sim::spec::BodySpec::parse(&text).unwrap();
    spec.life = Some(1.0);
    let mats = dft_sim::materials::MaterialTable::load(&data().join("materials.toml").to_string_lossy()).unwrap();
    dft_sim::planet::Planet::new(spec, mats).unwrap()
}

fn report(s: &Sim) {
    let (blasts, cracked, frozen, plants, fires) = s.specialist_totals();
    println!(
        "  t {:>5.0} s: {} cutters · out: {} sappers, {} tunnelers, {} heat-sink bots, {} foresters · blasts {blasts} ({cracked} cracked), shafts {} m, frozen {:.0} t, plants {:.1} t, fires {fires}",
        s.time(),
        s.harvesters_alive(),
        s.specialists_out(Unit::Sapper),
        s.specialists_out(Unit::Tunneler),
        s.specialists_out(Unit::HeatSink),
        s.specialists_out(Unit::Forester),
        s.tunnel_m,
        frozen / 1000.0,
        plants / 1000.0
    );
}

fn run(s: &mut Sim, until: f64) {
    for t in (60..=until as u64).step_by(60) {
        s.run(t as f64);
        if t % 300 == 0 {
            report(s);
        }
    }
    for l in s.production_lines() {
        println!("      {l}");
    }
}

#[test]
fn sappers_and_tunnelers_work_anywhere() {
    // (Sappers as a kept count here: made to order, they wait for cutters
    // struggling with hard rock; see tests/ground_units.rs.)
    let mut e = eco();
    e.units.sapper.stall_ratio = 0.0;
    let mut s = Sim::new(World::new(dft_sim::load_body(&data(), "tutorial-1-2km").unwrap()), e);
    // A lifeless rubble asteroid: no magma, no plants, so only those two.
    assert!(s.prod.bays_of(Unit::Sapper) > 0 && s.prod.bays_of(Unit::Tunneler) > 0);
    assert_eq!(s.prod.bays_of(Unit::HeatSink), 0);
    assert_eq!(s.prod.bays_of(Unit::Forester), 0);
    assert_eq!(s.prod.bays_of(Unit::Abductor), 0, "no body has animals");
    run(&mut s, 1200.0);
    let (blasts, cracked, ..) = s.specialist_totals();
    assert!(s.prod.built[Unit::Sapper.index()] > 0, "sappers were built");
    assert!(blasts > 0 && cracked > 0, "sappers went off and cracked the rock");
    assert!(s.prod.built[Unit::Tunneler.index()] > 0, "a tunneler was built");
    assert!(s.tunnel_m > 0, "and bored");
}

#[test]
fn heat_sink_bots_freeze_magma_on_a_lava_world() {
    let mut s = Sim::new(World::new(body("lava-world", 3.0)), eco());
    assert!(s.prod.bays_of(Unit::HeatSink) > 0);
    run(&mut s, 1200.0);
    let (_, _, frozen, ..) = s.specialist_totals();
    assert!(s.prod.built[Unit::HeatSink.index()] > 0, "heat-sink bots were built");
    assert!(frozen > 0.0, "and froze magma");
}

#[test]
fn foresters_take_plants_on_a_living_world() {
    let mut s = Sim::new(World::new(body("living-world", 3.0)), eco());
    assert!(s.prod.bays_of(Unit::Forester) > 0);
    run(&mut s, 1200.0);
    let (.., plants, _) = s.specialist_totals();
    assert!(s.prod.built[Unit::Forester.index()] > 0, "foresters were built");
    assert!(plants > 0.0, "and took plants");
}

#[test]
fn specialists_survive_a_save() {
    let planet = std::sync::Arc::new(dft_sim::load_body(&data(), "tutorial-1-2km").unwrap());
    let mut s = Sim::new(World::shared(planet.clone()), eco());
    s.run(600.0);
    s.finish_blasts();
    let mut w = dft_sim::save::W::default();
    s.write_save(&mut w);
    let l = Sim::read_save(&mut dft_sim::save::R(&w.0, 0), planet, eco()).unwrap();
    for u in Unit::SPECIALISTS {
        assert_eq!(l.specialists_out(u), s.specialists_out(u), "{} out", u.name());
    }
    assert_eq!(l.specialist_totals().0, s.specialist_totals().0);
    assert_eq!(l.prod.built, s.prod.built);
}

/// The refinery's fuser: on a lava world, which holds no uranium, it fuses
/// more once the fleet's is spent (mostly from iron and calcium), so
/// sappers keep coming past the fleet's charges; and every nuclear blast
/// leaves some unreacted uranium in its rubble for the cutters. (The fleet
/// brings uranium for three charges here, not the game's 25: the same
/// proof, the fleet's spent sooner. Waiting for the 26th sapper made this
/// the slowest test, up to 4,800 game seconds; code review, 14 Dec.)
#[test]
fn the_fuser_keeps_sappers_coming() {
    // (Sappers as a kept count: this is about their charges, not when they
    // are ordered.)
    let mut e = eco();
    e.units.sapper.stall_ratio = 0.0;
    // (Sappers only: tunnelers and heat sinks opening the lava world's magma
    // ocean set its liquid moving, which a test sees all of.)
    e.units.bay.retain(|b| matches!(b.unit, Unit::Cutter | Unit::Hauler | Unit::Sapper));
    const FLEET_CHARGES: u64 = 3;
    e.production.start_refined.insert("U".to_string(), 8.0 * FLEET_CHARGES as f64);
    let mut s = Sim::new(World::new(body("lava-world", 3.0)), e);
    assert!(s.prod.bays_of(Unit::Sapper) > 0);
    watch(&mut s, 600);
    // (On this world, where many of the first cutters die, the economy's
    // pace swings by minutes from run to run: on 29 Nov sand and magma
    // falling as columns left the 26th sapper just past 2,400 s. What's
    // tested is that the fuser keeps them coming, so give it time: on 2
    // Dec, a blast's front's pace changed, the 26th was past 3,600 s, with
    // 12 to 17 sappers by 2,400 s as today's changes were switched on and
    // off.)
    let mut t = 600.0;
    while s.prod.built[Unit::Sapper.index()] <= FLEET_CHARGES && t < 4800.0 {
        t += 300.0;
        s.run(t);
        println!("  t {t:>5.0} s: sappers built {}, fuser made {:.1}", s.prod.built[Unit::Sapper.index()], s.fuser.made.iter().sum::<f64>());
    }
    let made: f64 = s.fuser.made.iter().sum();
    assert!(made > 0.0, "the fuser made something");
    assert!(s.prod.built[Unit::Sapper.index()] > FLEET_CHARGES, "more sappers than the fleet's {FLEET_CHARGES} charges");
    let (_, _, doped, _) = s.charge_totals();
    assert!(doped > 0.0, "uranium left in the rubble");
    // And it survives a save.
    let mut w = dft_sim::save::W::default();
    s.finish_blasts();
    s.write_save(&mut w);
    let planet = s.world.planet.clone();
    let l = Sim::read_save(&mut dft_sim::save::R(&w.0, 0), planet, eco()).unwrap();
    assert_eq!(l.fuser.made, s.fuser.made);
    assert_eq!(l.charge_totals(), s.charge_totals());
}

/// With no uranium and no fuser, sappers get conventional charges: the same
/// 5 kt, from thousands of tonnes of explosive.
#[test]
fn conventional_charges_without_uranium() {
    let mut e = eco();
    e.units.sapper.stall_ratio = 0.0;
    e.units.bay.retain(|b| matches!(b.unit, Unit::Cutter | Unit::Hauler | Unit::Sapper));
    // (Cast as soon as the stockpile holds one: with only cutters mining it
    // takes too long to hold two.)
    e.units.sapper.charge_keep_back = 0.0;
    e.fuser.fuse.clear();
    e.production.start_refined.remove("U");
    // (Where the swarm landed when this was written: over the top of the map.)
    e.seed_swarm.highest_start = false;
    let mut s = Sim::new(World::new(body("lava-world", 3.0)), e);
    watch(&mut s, 2400);
    // (How soon the stockpile holds a charge's worth swings by minutes from
    // run to run on this world, where many of the first cutters die: on 28
    // Nov a small change elsewhere moved the first refining from 290 s to
    // 350 s and the first charge just past 2,400 s. What's tested is that
    // one is cast and goes off, so give it time.)
    let mut t = 2400.0;
    while (s.charge_totals().0 == 0 || s.specialist_totals().0 == 0) && t < 4200.0 {
        t += 300.0;
        s.run(t);
    }
    let (n, kg, doped, _) = s.charge_totals();
    assert!(n > 0, "conventional charges were cast");
    assert!(kg >= n as f64 * 3.0e6, "{kg} kg for {n} charges");
    assert_eq!(doped, 0.0, "no uranium, none left in rubble");
    assert!(s.specialist_totals().0 > 0, "and they went off");
}

fn watch(s: &mut Sim, until: u64) {
    let els = s.world.planet.mats.elements.clone();
    for t in (300..=until).step_by(300) {
        s.run(t as f64);
        let kg = |e: &str| s.stock.refined[els.index(e).unwrap()];
        println!(
            "  t {t:>5} s: refined t: U {:.3}, Fe {:.0}, Ca {:.0}, Al {:.0}, Mg {:.0}, O {:.0}, N {:.0} · energy {:.0} · sappers built {}, blasts {}",
            kg("U") / 1000.0, kg("Fe") / 1000.0, kg("Ca") / 1000.0, kg("Al") / 1000.0, kg("Mg") / 1000.0, kg("O") / 1000.0, kg("N") / 1000.0,
            s.energy,
            s.prod.built[Unit::Sapper.index()],
            s.specialist_totals().0
        );
        for l in s.charge_lines() {
            println!("   {l}");
        }
    }
}
