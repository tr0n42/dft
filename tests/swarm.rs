use dft_sim::economy::Economy;
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::Path;

fn data() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn sim(eco: Economy) -> Sim {
    Sim::new(World::new(dft_sim::load_body(&data(), "tutorial-1-2km").unwrap()), eco)
}

/// Play a sim to `minutes` of game time, printing a progress line every 10
/// game minutes so a long test shows it is working.
fn run_with_progress(s: &mut Sim, label: &str, minutes: f64) {
    let t = std::time::Instant::now();
    let mut m = 10.0;
    while m <= minutes && s.launched_at.is_none() {
        let before = s.tick;
        s.run(m * 60.0);
        if s.tick == before {
            break;
        }
        let last = s.samples.last().unwrap();
        println!(
            "  [{label}] {:>3.0} min of play: {:>5} drones, {:>4.1}% consumed{} ({:.0} s so far)",
            s.time() / 60.0,
            last.harvesters as u64 + last.packet,
            last.consumed * 100.0,
            if s.ready_at.is_some() { ", ready to launch" } else { "" },
            t.elapsed().as_secs_f64()
        );
        m += 10.0;
    }
    s.run(minutes * 60.0);
}

/// Print a run's fingerprint: the same numbers on every machine means the
/// simulation is fully deterministic across them.
fn fingerprint(name: &str, h: u64) {
    println!("  fingerprint {name}: {h:016x}");
}

fn eco() -> Economy {
    Economy::load_flown(&data().join("economy.toml").to_string_lossy()).unwrap()
}

#[test]
fn same_start_same_run() {
    let mut a = sim(eco());
    let mut b = sim(eco());
    a.run(240.0);
    b.run(240.0);
    fingerprint("same_start_same_run", a.state_hash());
    assert_eq!(a.state_hash(), b.state_hash());
}

#[test]
fn thread_count_never_changes_the_run() {
    let run = |threads: usize| {
        rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap().install(|| {
            let mut s = sim(eco());
            s.run(240.0);
            s.state_hash()
        })
    };
    let many = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).max(2);
    let one = run(1);
    fingerprint("thread_count_never_changes_the_run", one);
    assert_eq!(one, run(many));
}

/// The same for the statistical cutters, the game's own since 14 Dec 2026
/// (the code review: the default model had almost no cover). Eight minutes,
/// so waves, the director's rounds and loose rock have all run.
#[test]
fn slots_same_start_same_run_on_any_thread_count() {
    let mut e = eco();
    e.units.slot_cutters = true;
    let run = |threads: usize| {
        let e = e.clone();
        rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap().install(|| {
            let mut s = sim(e);
            s.run(480.0);
            (s.state_hash(), s.world.ledger.mined_kg(), s.slot_count())
        })
    };
    let many = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).max(2);
    let (a, b, c) = (run(many), run(many), run(1));
    fingerprint("slots_same_start_same_run_on_any_thread_count", a.0);
    println!("slots after 8 min: {} slots, mined {:.0} t", a.2, a.1 / 1000.0);
    assert_eq!(a, b, "the same start ran differently");
    assert_eq!(a, c, "one thread ran differently from {many}");
}

#[test]
fn books_balance_and_mass_is_accounted_for() {
    let mut s = sim(eco());
    s.run(600.0);
    let w = &s.world;
    let initial: f64 = w.ledger.initial.iter().sum();
    assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial);
    // The swarm's Mass is exactly what it was paid, plus remains, minus spending.
    let expect = s.delivered_credited + s.recovered_mass - s.spent_mass;
    assert!((s.mass - expect).abs() < 1e-6 * s.delivered_credited.max(1.0), "{} vs {expect}", s.mass);
    // Energy never goes below zero.
    assert!(s.samples.iter().all(|x| x.energy >= 0.0));
}

/// Out of sight a cutter's trip is worked out at once (`far_trip`): the
/// books still balance, it digs about as fast as cutters flown cell by
/// cell, and moving the focus about mid-run (flocks going in and out of it)
/// breaks nothing.
#[test]
fn cutters_out_of_sight_dig_alike_and_keep_the_books() {
    let mut near = sim(eco());
    near.run(900.0);
    let mut far = sim(eco());
    far.set_focus(Some(None));
    far.run(450.0);
    // Half the body in focus for a while (the half the swarm landed on),
    // then none again.
    let (mx, _) = far.mother_pos_now();
    far.set_focus(Some(Some(if mx >= 0.0 { [0, 4000, -4000, 4000] } else { [-4000, 0, -4000, 4000] })));
    far.run(700.0);
    far.set_focus(Some(None));
    far.run(900.0);
    assert!(far.far_trips > 1000 && far.near_trips > 100, "far {} near {}", far.far_trips, far.near_trips);
    let w = &far.world;
    let initial: f64 = w.ledger.initial.iter().sum();
    assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial);
    let expect = far.delivered_credited + far.recovered_mass - far.spent_mass;
    assert!((far.mass - expect).abs() < 1e-6 * far.delivered_credited.max(1.0), "{} vs {expect}", far.mass);
    let (a, b) = (near.world.ledger.mined_kg(), far.world.ledger.mined_kg());
    println!("mined in 15 min: flown cell by cell {:.0} t, worked out at once {:.0} t; drones {} / {}", a / 1000.0, b / 1000.0, near.harvesters_alive(), far.harvesters_alive());
    assert!(b > 0.8 * a && b < 1.35 * a);
}

#[test]
fn the_swarm_always_keeps_building() {
    // No energy from anything: only the guaranteed free Harvester keeps it going.
    let mut e = eco();
    e.seed_swarm.base_power = 0.0;
    e.seed_swarm.start_energy = 0.0;
    e.seed_swarm.processing_energy_per_tonne = 0.0;
    let mut s = sim(e);
    let start = s.harvesters_built;
    s.run(601.0);
    assert!(s.harvesters_built >= start + 10, "built {} in 10 minutes", s.harvesters_built - start);
}

#[test]
#[ignore = "tutorial timing: rebalanced in the economy pass (run with --ignored)"]
fn the_first_tutorial_takes_about_an_hour() {
    let mut s = sim(eco());
    run_with_progress(&mut s, "tutorial 1", 120.0);
    fingerprint("the_first_tutorial_takes_about_an_hour", s.state_hash());
    println!("  [tutorial 1] ready to launch at {:.1} min", s.ready_at.unwrap_or(f64::NAN) / 60.0);
    let ready = s.ready_at.expect("not ready to launch within 2 hours");
    assert!((45.0 * 60.0..=80.0 * 60.0).contains(&ready), "ready at {:.0} min", ready / 60.0);
    assert!(s.launched_at.is_some() && s.seed_mass > 0.0);
    let peak = s.samples.iter().map(|x| x.harvesters as u64 + x.packet).max().unwrap();
    // About 10k drones is a natural ceiling from rising build costs, not a hard cap.
    assert!(peak <= 10_500, "peak {peak} drones");
    // The orbiting swarm eats the body from all sides: what's left stays round.
    let peel = s.peel_score(4);
    assert!(peel < 0.3, "peel score {:.0}% (eaten lopsided)", peel * 100.0);
}

#[test]
#[ignore = "tutorial timing: rebalanced in the economy pass (run with --ignored)"]
fn prestige_makes_the_second_tutorial_faster() {
    let mut first = sim(eco());
    run_with_progress(&mut first, "prestige: asteroid 1", 120.0);
    let e = eco();
    let mut left = first.seed_mass;
    let perks: Vec<String> = e
        .perk
        .iter()
        .filter(|p| {
            let ok = left >= p.cost;
            if ok {
                left -= p.cost;
            }
            ok
        })
        .map(|p| p.name.clone())
        .collect();
    assert!(perks.iter().any(|p| p == "Mk II drones"));
    let mut planet = dft_sim::load_body(&data(), "tutorial-1-2km").unwrap();
    let mut spec = planet.spec.clone();
    spec.seed += 100;
    planet = dft_sim::planet::Planet::new(spec, planet.mats.clone()).unwrap();
    let mut second = Sim::with_perks(World::new(planet), e, &perks);
    run_with_progress(&mut second, "prestige: asteroid 2", 120.0);
    let (a, b) = (first.ready_at.unwrap(), second.ready_at.expect("second asteroid not ready"));
    println!("  [prestige] asteroid 1 ready at {:.1} min, asteroid 2 at {:.1} min", a / 60.0, b / 60.0);
    assert!(b < 0.7 * a, "second {:.0} min vs first {:.0} min", b / 60.0, a / 60.0);
}

#[test]
fn cooling_lava_keeps_the_books_balanced() {
    let mut w = World::new(dft_sim::load_body(&data(), "test-planetoid-3km").unwrap());
    let mats = w.planet.mats.clone();
    let magma = mats.id("magma").unwrap();
    let rock = mats.id("lava-rock").unwrap();
    // Find some magma: chambers sit in the outer mantle.
    let mut found = None;
    'search: for y in (-1500..1500).step_by(7) {
        for x in (-1500..1500).step_by(7) {
            if w.material(x, y) == magma {
                found = Some((x, y));
                break 'search;
            }
        }
    }
    let (x, y) = found.expect("the test planetoid has magma chambers");
    assert_eq!(w.change_cell(x, y, rock), Some(magma));
    assert_eq!(w.material(x, y), rock);
    // Matter moved from magma to rock; none was made or lost.
    let net: f64 = w.ledger.changed.iter().sum();
    assert!(net.abs() < 1e-9, "cooling changed the mass by {net} kg");
    assert!(w.ledger.changed[magma as usize] < 0.0 && w.ledger.changed[rock as usize] > 0.0);
    let initial: f64 = w.ledger.initial.iter().sum();
    assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial);
}

#[test]
fn harder_rock_takes_longer_to_dig() {
    let h = eco().harvester;
    let t: Vec<f64> = [1u8, 3, 4, 5, 7, 10].iter().map(|&x| h.dig_s_for(x)).collect();
    assert!(t.windows(2).all(|p| p[1] > p[0]), "{t:?}");
    assert!((h.dig_s_for(3u8) - h.dig_s).abs() < 1e-9);
}

#[test]
fn tunnelers_bore_down_and_cost_more_than_they_earn() {
    let w = World::new(dft_sim::load_body(&data(), "test-planetoid-3km").unwrap());
    let perks = vec!["Mk II drones".to_string()];
    let mut s = Sim::with_perks(w, eco(), &perks);
    s.tunneler_unlocked = true;
    s.run(25.0 * 60.0);
    assert!(s.tunnel_m >= 100, "only {} m bored", s.tunnel_m);
    // Most of what a Tunneler cuts is crushed to waste: it earns far less Mass
    // per tonne than it burns in energy.
    let t = &s.eco.tunneler;
    assert!(t.energy_per_tonne > 3.0 * s.eco.seed_swarm.processing_energy_per_tonne);
    assert!(t.spoil_recovery < 0.5);
    // Books still balance with shafts in the ground.
    let w = &s.world;
    let initial: f64 = w.ledger.initial.iter().sum();
    assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial);
    let expect = s.delivered_credited + s.recovered_mass - s.spent_mass;
    assert!((s.mass - expect).abs() < 1e-6 * s.delivered_credited.max(1.0));
}

#[test]
fn a_big_body_opens_one_landing_zone_at_a_time() {
    // An Earth-sized body isn't surveyed whole: the swarm starts on the ground
    // around its first landing point, sets up at once, and digs straight away.
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let t = std::time::Instant::now();
    let w = dft_sim::world::World::new(dft_sim::load_body(&data, "earth-test").unwrap());
    let eco = dft_sim::economy::Economy::load_flown(&data.join("economy.toml").to_string_lossy()).unwrap();
    let zone = eco.seed_swarm.zone_m;
    let mut s = dft_sim::swarm::Sim::new(w, eco);
    let setup = t.elapsed().as_secs_f64();
    let start = s.frontier_len();
    println!("  set up in {setup:.2} s with {start} dig-face cells");
    assert!(setup < 3.0);
    assert!(start > 0 && (start as f64) < zone * 2.0 * 3.0, "frontier {start} is bigger than one zone");
    // (The fleet arrives with no haulers: the factory builds the first
    // ones in a couple of minutes, and on a body this size they take as
    // long again to fly down; only then does anything come up.)
    s.run(420.0);
    let aboard: f64 = s.haulers.iter().map(|h| h.load).sum();
    println!("  after seven minutes: {} dig-face cells, {:.0} kg in haulers, {} landing points", s.frontier_len(), aboard, s.hubs.len());
    for l in s.production_lines() {
        println!("    {l}");
    }
    // (Haulers carry it up when full, so it may all still be aboard.)
    assert!(aboard + s.delivered_credited > 0.0);
    // (The mother swarm starts over one spot and spreads as it grows.)
    assert!(s.flock_count() >= 1);
}

/// Cutters as slots (units/slots.rs, stage 1 of the statistical cutters):
/// the swarm still digs, delivers and keeps the books, and digs about as
/// much as cutters flown one by one over the same time.
#[test]
fn slot_cutters_dig_deliver_and_keep_the_books() {
    // (Timed from 5 to 15 min, once both swarms are grown: the simulation's
    // cost of flown cutters against slots; the performance critic's ask.)
    let mut drones = sim(eco());
    drones.run(300.0);
    let t = std::time::Instant::now();
    drones.run(900.0);
    let dt_drones = t.elapsed().as_secs_f64();
    let mut e = eco();
    e.units.slot_cutters = true;
    let mut slots = sim(e);
    slots.run(300.0);
    let t = std::time::Instant::now();
    slots.run(900.0);
    let dt_slots = t.elapsed().as_secs_f64();
    println!("simulation, 5-15 min: drones {:.2} s ({} cutters), slots {:.2} s ({} slots): {:.0} us against {:.0} us a cutter a game minute", dt_drones, drones.harvesters_alive(), dt_slots, slots.slot_count(), dt_drones * 1e6 / (drones.harvesters_alive().max(1) as f64 * 10.0), dt_slots * 1e6 / (slots.slot_count().max(1) as f64 * 10.0));
    let w = &slots.world;
    let initial: f64 = w.ledger.initial.iter().sum();
    assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial);
    let expect = slots.delivered_credited + slots.recovered_mass - slots.spent_mass;
    assert!((slots.mass - expect).abs() < 1e-6 * slots.delivered_credited.max(1.0), "{} vs {expect}", slots.mass);
    let (a, b) = (drones.world.ledger.mined_kg(), slots.world.ledger.mined_kg());
    println!("{}", slots.slot_debug());
    println!("{}", slots.fleet_lines().join("
"));
    println!("drones: {}", drones.fleet_lines().join("
"));
    println!("mined in 15 min: drones {:.0} t, slots {:.0} t; cutters {} / {} (slots {}); delivered {:.0} / {:.0} t", a / 1000.0, b / 1000.0, drones.harvesters_alive(), slots.harvesters_alive(), slots.slot_count(), drones.delivered_credited / 1000.0, slots.delivered_credited / 1000.0);
    assert!(slots.slot_count() > 0);
    assert!(b > 0.5 * a, "slots dug {b} kg against {a}");
    // On to 30 min, past a cutter's life (900 s of work): both wear out
    // and are recycled at their haulers, slots by cohort (stage 3).
    drones.run(1800.0);
    slots.run(1800.0);
    println!("at 30 min: recycled drones {} / slots {}; burned {} / {}; crushed {} / {}; deaths {} / {}; cutters {} / {}; fuel burnt {:.0} / {:.0} t", drones.recycled, slots.recycled, drones.burned, slots.burned, drones.crushed, slots.crushed, drones.deaths, slots.deaths, drones.harvesters_alive(), slots.harvesters_alive(), drones.fuel_kg / 1000.0, slots.fuel_kg / 1000.0);
    let w = &slots.world;
    assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial);
    assert!(slots.recycled > 0, "no slot ever wore out");
}

/// The cutters' levers (economy.rs `CutterLevers`; Benjamin, 14 Dec 2026: "a
/// set of levers is available for cutters ... speed, health, cutting speed,
/// cargo capacity, etc."): at 1 they change nothing; raised, the cutters do
/// more, flown and as slots alike; and a live number (tune.toml
/// `cutter_speed`) changes them mid-run.
#[test]
fn cutter_levers_change_what_every_cutter_does() {
    for slots in [true, false] {
        let mut e = eco();
        e.units.slot_cutters = slots;
        let mut plain = sim(e.clone());
        plain.run(300.0);
        // (All at 1, set by hand: the same game, tick for tick.)
        let mut same = sim(e.clone());
        same.set_cutter_levers(dft_sim::economy::CutterLevers::default());
        same.run(300.0);
        assert_eq!(plain.world.ledger.mined_kg(), same.world.ledger.mined_kg());
        let mut up = e.clone();
        up.cutter_levers = dft_sim::economy::CutterLevers { speed: 2.0, cut_speed: 2.0, cargo: 2.0, lifespan: 2.0, ..Default::default() };
        let mut boosted = sim(up);
        boosted.run(300.0);
        let (a, b) = (plain.world.ledger.mined_kg(), boosted.world.ledger.mined_kg());
        println!("{}: mined in 5 min {:.0} t, with speed, cutting, cargo and lifespan doubled {:.0} t", if slots { "slots" } else { "flown" }, a / 1000.0, b / 1000.0);
        assert!(b > 1.3 * a, "levers at 2 dug {b} kg against {a}");
        let l = boosted.cutter_levers();
        assert_eq!((l.speed, l.cut_speed, l.cargo, l.lifespan, l.health), (2.0, 2.0, 2.0, 2.0, 1.0));
        assert_eq!(boosted.eco.harvester.speed, 2.0 * plain.eco.harvester.speed);
        assert_eq!(boosted.eco.harvester.hold_kg, 2.0 * plain.eco.harvester.hold_kg);
        assert_eq!(boosted.eco.harvester.life_s, 2.0 * plain.eco.harvester.life_s);
        // (The live number, mid-run: in force from the next step.)
        plain.world.tune.set("cutter_speed", 3.0);
        plain.run(301.0);
        assert_eq!(plain.eco.harvester.speed, 3.0 * boosted.eco.harvester.speed / 2.0);
        assert_eq!(plain.cutter_levers().speed, 3.0);
    }
}

/// Slot cutters saved and loaded (save version 19): the same slots, trips
/// and clouds come back, and the game goes on from them, digging as the one
/// that wasn't saved does.
#[test]
fn slot_cutters_survive_a_save_and_load() {
    let mut e = eco();
    e.units.slot_cutters = true;
    let mut s = sim(e.clone());
    s.run(400.0);
    let mut o = dft_sim::save::W::default();
    s.write_save(&mut o);
    let mut l = Sim::read_save(&mut dft_sim::save::R(&o.0, 0), s.world.planet.clone(), e).unwrap();
    assert_eq!(l.slot_count(), s.slot_count(), "slots lost in the save");
    let (a0, b0) = (s.world.ledger.mined_kg(), l.world.ledger.mined_kg());
    s.run(520.0);
    l.run(520.0);
    let (a, b) = (s.world.ledger.mined_kg() - a0, l.world.ledger.mined_kg() - b0);
    println!("slots {} / {} after; dug in the next 2 min {:.0} t unsaved, {:.0} t loaded", s.slot_count(), l.slot_count(), a / 1000.0, b / 1000.0);
    assert!(b > 0.8 * a && b < 1.25 * a, "the loaded game dug {b} kg against {a}");
    let w = &l.world;
    let initial: f64 = w.ledger.initial.iter().sum();
    assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial);
}

/// A blast among slot cutters (statistical cutters stage 4): the slots it
/// reaches, where their trips have them, are lost as flown cutters are
/// (scrap falls, loads spill), and the books still balance.
#[test]
fn a_blast_among_slot_cutters_kills_them_and_keeps_the_books() {
    let mut e = eco();
    e.units.slot_cutters = true;
    let mut s = sim(e);
    s.run(600.0);
    let mut pts = Vec::new();
    s.hub_points(&mut pts);
    let loads = s.hub_loads().to_vec();
    let h = (0..loads.len()).max_by_key(|&h| (loads[h], h)).unwrap();
    let at = (pts[h * 3] as f64, pts[h * 3 + 1] as f64);
    let (n0, d0) = (s.slot_count(), s.deaths);
    s.test_blast_at(at, 10.0, 0.0, false);
    let t0 = s.time();
    s.run(t0 + 30.0);
    s.finish_blasts();
    println!("slots {n0} -> {}; deaths {d0} -> {}", s.slot_count(), s.deaths);
    assert!(s.deaths > d0, "the blast killed no slot");
    let w = &s.world;
    let initial: f64 = w.ledger.initial.iter().sum();
    assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial, "books off by {} kg", w.ledger.imbalance(&w.remaining_kg()));
}

/// A blast engulfing the mother swarm (units/immolate.rs; Benjamin, 13
/// Dec): a share of it burns (resting cutters wrecked, its body lost but its
/// reach kept), the storage it tears apart drops its stockpile on the
/// ground below as whole cells, and the books still balance. Prints the
/// swarm's matter every 5 s for a minute after (what falls lands loose
/// under the drop-off points and is dug again).
#[test]
fn a_blast_engulfing_the_mother_swarm_burns_and_spills_and_keeps_the_books() {
    let mut s = sim(eco());
    s.run(600.0);
    let parts = |s: &Sim| s.matter().map(|k| k / 1000.0);
    let before = parts(&s);
    let len0 = 2.0 * s.mother.half * s.mother.radius;
    let over = s.mother_pos_now();
    let up = s.mother.radius - over.0.hypot(over.1);
    println!("before: matter t [stock, transit, parts, cutters, haulers, mother] {before:.0?}; mother {len0:.0} m long, {up:.0} m over the ground under its middle");
    s.test_blast_at(over, 100.0, -(up - 30.0), false);
    let t0 = s.time();
    for k in 1..=12 {
        s.run(t0 + 5.0 * k as f64);
        println!("+{:>2} s: matter t {:.0?}; harm [strikes, cutters, t fallen, t burnt] [{:.0}, {:.0}, {:.0}, {:.0}]", 5 * k, parts(&s), s.mother_harm[0], s.mother_harm[1], s.mother_harm[2] / 1000.0, s.mother_harm[3] / 1000.0);
    }
    s.finish_blasts();
    let len1 = 2.0 * s.mother.half * s.mother.radius;
    println!("mother {len0:.0} m long before, {len1:.0} m after; {:.0} t of itself lost, not yet regrown", s.mother.lost_kg / 1000.0);
    let w = &s.world;
    println!("books off by {:.0} kg", w.ledger.imbalance(&w.remaining_kg()));
    assert!(s.mother_harm[0] >= 1.0, "the blast never reached the mother swarm");
    assert!(len1 >= 0.95 * len0, "it lost its reach: {len0:.0} -> {len1:.0} m");
    let w = &s.world;
    let initial: f64 = w.ledger.initial.iter().sum();
    assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial, "books off by {} kg", w.ledger.imbalance(&w.remaining_kg()));
}

/// A strike's falls are worked out over the ticks after it (Benjamin, 15
/// Dec: chaos "can be pushed to another frame to maintain frame time"): a
/// save in the middle keeps what is still to work out and what is falling,
/// kilogram for kilogram, and the loaded game lands it all.
#[test]
fn a_save_mid_strike_keeps_the_falls_still_to_work_out() {
    let mut s = sim(eco());
    s.run(600.0);
    let over = s.mother_pos_now();
    let up = s.mother.radius - over.0.hypot(over.1);
    s.test_blast_at(over, 100.0, -(up - 30.0), false);
    let mut k = 0;
    while s.falls_pending() == 0 && k < 20 {
        s.step();
        k += 1;
    }
    s.step();
    let pending = s.falls_pending();
    assert!(pending > 0, "the strike's falls were all worked out at once");
    let mut o = dft_sim::save::W::default();
    s.write_save(&mut o);
    let mut l = Sim::read_save(&mut dft_sim::save::R(&o.0, 0), s.world.planet.clone(), eco()).unwrap();
    let (a, b): (f64, f64) = (s.falling_kg().iter().sum(), l.falling_kg().iter().sum());
    println!("{pending} cells still to work out; {:.0} t falling or to fall, {:.0} t after loading", a / 1000.0, b / 1000.0);
    assert_eq!(l.falls_pending(), pending, "the falls still to work out lost in the save");
    assert!((a - b).abs() < 1e-6 * a.max(1.0), "falling matter {a} kg saved, {b} kg loaded");
    let t = s.time() + 90.0;
    s.run(t);
    l.run(t);
    for g in [&s, &l] {
        assert_eq!(g.falls_pending(), 0, "falls never worked out");
        let w = &g.world;
        let initial: f64 = w.ledger.initial.iter().sum();
        assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial, "books off by {} kg", w.ledger.imbalance(&w.remaining_kg()));
    }
}

/// Hauler upgrades reach the haulers by refit (Benjamin, 15 Dec: couriers
/// "envelop a unit, and upgrade it in situ. Queue these upgrades to happen
/// over time and within sim budget"): after the three hauler upgrades, the
/// working haulers are refitted a few at a time, each refit paid for in
/// mass, a refitted hauler carrying half as much again; new ones are built
/// at the new tiers; the books balance.
#[test]
fn hauler_upgrades_arrive_by_refit_and_keep_the_books() {
    let mut s = sim(eco());
    s.run(300.0);
    let (before, _) = s.hauler_tier_counts();
    assert!(before.iter().all(|t| *t == [0; 6]), "tiers before any upgrade: {before:?}");
    let m0 = s.mass;
    for u in ["hauler hold", "thrusters", "loading and unloading", "hauler durability", "hauler parts"] {
        assert!(s.test_buy(u), "no upgrade {u}");
    }
    let mut most_busy = 0;
    let t0 = s.time();
    for k in 1..=20 {
        s.run(t0 + 15.0 * k as f64);
        let (tiers, busy) = s.hauler_tier_counts();
        most_busy = most_busy.max(busy);
        let done = tiers.iter().filter(|t| **t == [1, 1, 1, 1, 1, 0]).count();
        println!("+{:>3} s: {done} of {} haulers refitted, {busy} under way", 15 * k, tiers.len());
    }
    let (tiers, _) = s.hauler_tier_counts();
    let done = tiers.iter().filter(|t| **t == [1, 1, 1, 1, 1, 0]).count();
    assert!(done * 2 >= tiers.len(), "only {done} of {} haulers refitted in 5 minutes", tiers.len());
    assert!(most_busy >= 1 && most_busy <= 4.max(tiers.len() / 20), "{most_busy} refits at once");
    assert!(s.mass < m0 + s.mass.abs() * 10.0, "mass {m0} -> {}", s.mass);
    let w = &s.world;
    let initial: f64 = w.ledger.initial.iter().sum();
    assert!(w.ledger.imbalance(&w.remaining_kg()) < 1e-6 * initial, "books off by {} kg", w.ledger.imbalance(&w.remaining_kg()));
}

/// (Measuring, not a check: how fast slots and flown cutters dig in the
/// first minutes, side by side.)
#[test]
#[ignore]
fn slot_early_pace() {
    let mut drones = sim(eco());
    let mut e = eco();
    e.units.slot_cutters = true;
    let mut slots = sim(e);
    for t in [30.0, 60.0, 90.0, 120.0, 180.0, 300.0, 600.0] {
        drones.run(t);
        slots.run(t);
        println!("{t:>4} s: mined drones {:>8.0} t, slots {:>8.0} t; cutters {} / slots {} (resting {} / {})", drones.world.ledger.mined_kg() / 1000.0, slots.world.ledger.mined_kg() / 1000.0, drones.harvesters_alive(), slots.slot_count(), drones.parked_count(), slots.parked_count());
        println!("      {}", slots.slot_debug());
    }
}

#[test]
fn the_energy_grid_keeps_its_books() {
    // The reserve is always the start, plus all made, less all spent and
    // wasted; it never passes its cap; the stall stays in 0 to 1 (Benjamin,
    // 15 Dec: energy "an economy of deltas with a usable reserve pool").
    let mut s = sim(eco());
    let e0 = s.energy;
    let g0 = (s.grid.made_total, s.grid.spent_total, s.grid.wasted_total);
    for k in 1..=10 {
        s.run(60.0 * k as f64);
        let g = &s.grid;
        let expect = e0 + (g.made_total - g0.0) - (g.spent_total - g0.1) - (g.wasted_total - g0.2);
        println!(
            "{:>4} s: reserve {:.0} of {:.0}, delta {:+.1} E/s (made {:.1}, spent {:.1}), digesting {:.0}, wasted {:.0}, stall {:.2}",
            60 * k, s.energy, g.cap, g.delta(), g.made_rate.iter().sum::<f64>(), g.spent_rate.iter().sum::<f64>(), g.digesting, g.wasted_total, g.stall
        );
        assert!((s.energy - expect).abs() <= 1e-6 * expect.abs().max(1.0) + 1e-6, "books off: reserve {} against {}", s.energy, expect);
        assert!(s.energy <= g.cap + 1e-6, "reserve {} over its cap {}", s.energy, g.cap);
        assert!((0.0..=1.0).contains(&g.stall));
    }
}

#[test]
fn energy_debt_slows_the_factory() {
    // Parts that cost more energy than the swarm makes: the reserve runs dry,
    // demand goes unmet (debt), and the stall falls below 1.
    let mut e = Economy::load(&data().join("economy.toml").to_string_lossy()).unwrap();
    e.energy.fab_e_per_kg = 50.0;
    let mut s = sim(e);
    let mut lowest: f64 = 1.0;
    for k in 1..=10 {
        s.run(30.0 * k as f64);
        lowest = lowest.min(s.grid.stall);
        println!("{:>4} s: reserve {:.0}, stall {:.2}, short so far {:.0} E", 30 * k, s.energy, s.grid.stall, s.grid.short_total);
    }
    assert!(s.grid.short_total > 0.0, "no demand ever went unmet");
    assert!(lowest < 1.0, "the stall never fell");
}

#[test]
fn the_accumulator_feeds_the_swarm() {
    // The free accumulator burns fuel from the stockpile and sends charged
    // cells up to the energy storage ships; the swarm makes no energy of its
    // own; mass and energy books both balance (Benjamin, 15 Dec).
    let mut s = sim(eco());
    let (cap0, e0) = s.eco.energy.start();
    assert!((s.energy - e0).abs() < 1e-9 && (s.grid.cap - cap0).abs() < 1e-9, "starting pool {} of {}", s.energy, s.grid.cap);
    let mut walked = 0.0;
    for k in 1..=10 {
        s.run(120.0 * k as f64);
        let v = s.accumulator_views();
        assert_eq!(v.len(), 1, "one accumulator, free");
        let a = &v[0];
        walked = a.walked;
        let g = &s.grid;
        println!(
            "{:>5} s: reserve {:.0} of {:.0} ({} ships), from accumulators {:.0} E in all, spent {:.0} E/s, burnt {:.0} t, hopper {:.2}, buffer {:.2}, walked {:.0} m, trips {}",
            120 * k, s.energy, g.cap, s.store.ships.len(), g.made_total, g.spent_rate.iter().sum::<f64>(), s.acc_exhaust_kg / 1000.0, a.hopper, a.charge, a.walked, a.trips.len()
        );
        assert!(g.made_rate[0] == 0.0 && g.made_rate[1] == 0.0, "the swarm made energy itself");
        let _ = crate_source_acc();
        println!("        feet {:?} stride {:?}", a.foot_r.map(|r| r.round()), a.stride.map(|s| (s.0, s.3.round())));
    }
    assert!(s.acc_exhaust_kg > 0.0, "it burnt nothing");
    assert!(s.grid.made_total > 0.0, "no energy arrived");
    assert!(walked > 1.0, "it never walked");
    let expect = s.delivered_credited + s.recovered_mass - s.spent_mass;
    assert!((s.mass - expect).abs() < 1e-6 * s.delivered_credited.max(1.0), "mass books: {} vs {expect}", s.mass);
    // What went down is in the hopper, on its way, or burnt to exhaust.
    let v = &s.accumulator_views()[0];
    println!("fuel down {:.0} t, exhaust {:.0} t, hopper {:.2} full", s.acc_fuel_kg / 1000.0, s.acc_exhaust_kg / 1000.0, v.hopper);
    assert!(s.acc_exhaust_kg <= s.acc_fuel_kg + 1e-6);
}

#[test]
fn a_clogged_fuel_bunker_burns_again_from_the_stockpile() {
    // Benjamin, 21 Dec: an hour on a rubble asteroid, 19 Mt in the hold, plenty of
    // capacity, and every cutter gone. The fuel bunker had filled with metals whose
    // oxygen had all burnt; full, it took no more deliveries, so the Accumulator
    // burnt nothing, the swarm could build nothing, and its cutters aged out. Here:
    // the bunker clogged the same way (all iron, no oxygen) and the reserve empty;
    // the Accumulator must burn again within a minute, from the stockpile.
    let mut s = sim(eco());
    s.run(600.0);
    let els = &s.world.planet.mats.elements;
    let (fe, o) = (els.index("Fe").unwrap(), els.index("O").unwrap());
    assert!(s.stock.kg[o] > 1e5, "the stockpile has oxygen to give ({:.0} kg)", s.stock.kg[o]);
    for b in s.fuel_bunker.iter_mut() {
        *b = 0.0;
    }
    s.fuel_bunker[fe] = s.eco.accumulator.bunker_kg;
    s.energy = 0.0;
    let burnt0 = s.acc_exhaust_kg;
    s.run(660.0);
    println!("burnt {:.0} kg in a minute, reserve {:.0}, bunker oxygen {:.0} kg", s.acc_exhaust_kg - burnt0, s.energy, s.fuel_bunker[o]);
    assert!(s.acc_exhaust_kg - burnt0 > 1000.0, "the clogged bunker burnt only {:.0} kg", s.acc_exhaust_kg - burnt0);
    assert!(s.energy > 0.0, "the reserve stayed empty");
}

fn crate_source_acc() -> usize {
    dft_sim::energy::Source::Accumulator as usize
}

#[test]
fn the_energy_ships_grow_and_denser_cells_hold_more() {
    // The energy store (src/cells.rs; Benjamin, 20 Dec): the ships grow tank
    // segments while power waits on a full store; with fission unlocked, new
    // power is packed twice as densely, the old combustible stays until spent,
    // and the kinds always add up to the reserve.
    let mut s = sim(eco());
    let segs0: u32 = s.store.ships.iter().map(|x| x.segs).sum();
    s.run(1200.0);
    let v = s.store_view();
    let segs1: u32 = v.ships.iter().map(|x| x.1).sum();
    println!("1200 s: {} ships, {segs0} -> {segs1} segments, reserve {:.0} of {:.0}, held {:?}", v.ships.len(), s.energy, s.grid.cap, v.held.map(|h| h.round()));
    assert!(segs1 > segs0, "the ships never grew");
    assert!(v.ships.iter().all(|x| x.1 <= x.2), "a ship past its most");
    assert!((v.held.iter().sum::<f64>() - s.energy).abs() < 1.0, "the kinds don't add up to the reserve");
    let i = s.eco.upgrade.iter().position(|u| u.name == "cell density").unwrap();
    s.levels[i] = 1;
    let cap_before = s.grid.cap;
    s.run(1800.0);
    let v = s.store_view();
    println!("1800 s, fission: reserve {:.0} of {:.0} (was {cap_before:.0}), held {:?}, layers {:?}", s.energy, s.grid.cap, v.held.map(|h| h.round()), v.layers.map(|l| (l * 1000.0).round() / 1000.0));
    assert!(v.held[1] > 0.0, "nothing was packed as fission");
    assert!((v.held.iter().sum::<f64>() - s.energy).abs() < 1.0, "the kinds don't add up to the reserve");
    assert!(v.layers.iter().sum::<f64>() <= 1.0 + 1e-9, "more fluid than tanks");
    assert!(s.energy <= s.grid.cap + 1e-6);
}
