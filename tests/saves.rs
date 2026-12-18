//! Saving a game mid-play and loading it back.
use dft_sim::economy::Economy;
use dft_sim::save::{R, W};
use dft_sim::swarm::Sim;
use dft_sim::world::World;
use std::path::Path;
use std::sync::Arc;

fn data() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("data")
}

fn eco() -> Economy {
    Economy::load_flown(&data().join("economy.toml").to_string_lossy()).unwrap()
}

fn round_trip(body: &str, minutes: f64, free: Option<u64>) {
    round_trip_with(body, minutes, free, eco());
}

fn round_trip_with(body: &str, minutes: f64, free: Option<u64>, eco: Economy) {
    let planet = Arc::new(dft_sim::load_body(&data(), body).unwrap());
    let mut s = Sim::new(World::shared(planet.clone()), eco.clone());
    s.free_drones = free;
    s.run(minutes * 60.0);
    let t = std::time::Instant::now();
    s.finish_blasts();
    let mut o = W::default();
    s.write_save(&mut o);
    let raw = o.0;
    let packed = dft_sim::save::pack(b"TEST", 1, &raw);
    let save_s = t.elapsed().as_secs_f64();
    let t = std::time::Instant::now();
    let back = dft_sim::save::unpack(b"TEST", 1, &packed).unwrap();
    let mut l = Sim::read_save(&mut R(&back, 0), planet, eco).unwrap();
    l.free_drones = free;
    let load_s = t.elapsed().as_secs_f64();
    println!(
        "{body} at {minutes} min: {} drones, frontier {}, loose {}, save {:.1} MB raw / {:.2} MB packed in {:.2} s, load {:.2} s",
        s.drone_count(),
        s.frontier_len(),
        s.bodies.count(),
        raw.len() as f64 / 1e6,
        packed.len() as f64 / 1e6,
        save_s,
        load_s
    );
    assert_eq!(l.tick, s.tick);
    assert_eq!(l.drone_count(), s.drone_count());
    assert_eq!(l.hubs.len(), s.hubs.len());
    assert_eq!(l.energy, s.energy);
    assert_eq!(l.mass, s.mass);
    // The dig face comes back whole (cells that moved since are dropped).
    // (1% of it, or 50 cells: an Accumulator's footfalls throw the ground under its feet aside
    // as rubble, and those cells are moving when it is saved (18 Dec).)
    let slack = (s.frontier_len() / 100).max(50);
    assert!(l.frontier_len() + slack >= s.frontier_len(), "frontier {} vs {}", l.frontier_len(), s.frontier_len());
    if s.bodies.count() == 0 {
        assert_eq!(l.world.state_hash(), s.world.state_hash());
    }
    // And the loaded game carries on digging.
    let before = l.consumed_share();
    let t0 = l.time();
    l.run(t0 + 120.0);
    assert!(l.consumed_share() > before, "the loaded game should keep digging");
    // (Cutters of either kind: flown ones are drones, statistical ones slots.)
    assert!(l.drone_count() as u64 + l.slot_count() > 0);
}

#[test]
fn save_and_load_small_body() {
    round_trip("tutorial-1-2km", 20.0, None);
}

/// The same with the statistical cutters, the game's own (the code review
/// of 14 Dec 2026).
#[test]
fn save_and_load_small_body_slots() {
    let mut e = eco();
    e.units.slot_cutters = true;
    round_trip_with("tutorial-1-2km", 20.0, None, e);
}

#[test]
fn save_and_load_free_swarm() {
    round_trip("rubble-asteroid", 5.0, Some(3000));
}

/// A damaged save is refused with a message, never a crash (the code review
/// of 14 Dec 2026: counts read from the file were trusted, so a flipped bit
/// could ask for gigabytes or index past a table). A real save, of a game
/// with slots, flown specialists and loose rock, is cut short at many
/// lengths and has bytes turned over at many places; each must load or be
/// refused, and none may panic.
#[test]
fn a_damaged_save_is_refused_not_a_crash() {
    let planet = Arc::new(dft_sim::load_body(&data(), "tutorial-1-2km").unwrap());
    let mut e = eco();
    e.units.slot_cutters = true;
    let mut s = Sim::new(World::shared(planet.clone()), e.clone());
    s.run(150.0);
    s.finish_blasts();
    let mut o = W::default();
    s.write_save(&mut o);
    let raw = o.0;
    assert!(Sim::read_save(&mut R(&raw, 0), planet.clone(), e.clone()).is_ok());
    let try_load = |bytes: &[u8]| -> Result<bool, String> {
        let (p, e) = (planet.clone(), e.clone());
        let b = bytes.to_vec();
        std::panic::catch_unwind(move || Sim::read_save(&mut R(&b, 0), p, e).is_ok()).map_err(|x| x.downcast_ref::<String>().cloned().or_else(|| x.downcast_ref::<&str>().map(|m| m.to_string())).unwrap_or_default())
    };
    let quiet = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut faults: Vec<String> = Vec::new();
    let (mut refused, mut loaded) = (0, 0);
    // Cut short.
    for k in 0..200 {
        let n = raw.len() * k / 200;
        match try_load(&raw[..n]) {
            Ok(true) => loaded += 1,
            Ok(false) => refused += 1,
            Err(m) => faults.push(format!("cut to {n} of {}: {m}", raw.len())),
        }
    }
    // Bytes turned over, eight at a time (so a whole count goes bad).
    for k in 0..600 {
        let at = (raw.len() - 8) * k / 600;
        let mut b = raw.clone();
        for x in &mut b[at..at + 8] {
            *x ^= 0xFF;
        }
        match try_load(&b) {
            Ok(true) => loaded += 1,
            Ok(false) => refused += 1,
            Err(m) => faults.push(format!("bytes {at}..{} turned over: {m}", at + 8)),
        }
    }
    std::panic::set_hook(quiet);
    println!("damaged saves: {refused} refused, {loaded} loaded all the same (the damage was in a number, not a count), {} crashed", faults.len());
    for f in faults.iter().take(12) {
        println!("  {f}");
    }
    assert!(faults.is_empty(), "{} damaged saves crashed the loader", faults.len());
    // (And the packed file: a bad length or stream is refused.)
    let packed = dft_sim::save::pack(b"TEST", 1, &raw);
    let mut bad = packed.clone();
    bad[8..16].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(dft_sim::save::unpack(b"TEST", 1, &bad).is_err());
    let mut bad = packed.clone();
    let mid = 16 + (bad.len() - 16) / 2;
    bad[mid] ^= 0x55;
    let _ = dft_sim::save::unpack(b"TEST", 1, &bad);
    assert!(dft_sim::save::unpack(b"TEST", 1, &packed[..packed.len() / 2]).is_err());
}
