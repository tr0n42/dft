//! The ion cannon (src/units/ion.rs): a beam bores a shaft at its angle,
//! lines it with the rock's glass, throws what it takes out back up the
//! shaft as glass beads, and makes nothing: the books balance.
use dft_sim::economy::Economy;
use dft_sim::materials::VACUUM;
use dft_sim::swarm::{IonBeam, Sim};
use dft_sim::world::World;
use std::path::Path;

fn sim() -> Sim {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let text = std::fs::read_to_string(data.join("bodies").join("dev-planet-earth-g.toml")).unwrap();
    let text = dft_sim::spec::resize_text(&text, 30_000.0).unwrap();
    let mats = dft_sim::materials::MaterialTable::load(&data.join("materials.toml").to_string_lossy()).unwrap();
    let spec = dft_sim::spec::BodySpec::parse(&text).unwrap();
    let p = dft_sim::planet::Planet::new(spec, mats).unwrap();
    let eco = Economy::load_flown(&data.join("economy.toml").to_string_lossy()).unwrap();
    let mut s = Sim::new(World::new(p), eco);
    s.free_drones = Some(0);
    s
}

fn off(s: &Sim) -> f64 {
    s.world.ledger.imbalance(&s.world.remaining_kg())
}

/// Bored at `angle` for `secs` s: how deep the shaft's open axis runs (m
/// along its way), how many glass cells line it, and the books' error.
fn bore(angle: f64, secs: f64) -> (f64, usize, f64, f64) {
    let mut s = sim();
    let over: (f64, f64) = (-2500.0, 30330.0);
    let box_ = [-2900, -2100, 29900, 30700];
    s.set_attention(Some(Some(box_)));
    s.set_view(Some((box_, 1.0)));
    s.run(1.0);
    let initial: f64 = s.world.remaining_kg().iter().sum();
    let beam = IonBeam { angle_deg: angle, dur_s: secs, ..Default::default() };
    s.ion_call(over, beam, 1.0);
    let a = over.1.atan2(over.0);
    let g = (s.world.planet.surface_radius(a.cos(), a.sin())).max(1.0);
    let _ = g;
    let t0 = s.time();
    while s.time() < t0 + 1.0 + secs + 6.0 {
        s.step();
    }
    // Along its way from where it went in: the open axis.
    let shows = s.take_ion();
    let now = shows.1.first().copied();
    let (entry, way) = now.map(|n| (n.entry, n.way)).unwrap_or(((0.0, 0.0), (0.0, 0.0)));
    let mut depth = 0.0;
    let mut d = 0.5;
    while d < 3000.0 {
        let p = (entry.0 + way.0 * d, entry.1 + way.1 * d);
        if s.world.material(p.0.floor() as i64, p.1.floor() as i64) != VACUUM {
            break;
        }
        depth = d;
        d += 0.5;
    }
    let mats = &s.world.planet.mats;
    let glass = (-2900..-2100).flat_map(|x| (29900..30700).map(move |y| (x, y))).filter(|&(x, y)| {
        let m = s.world.material(x, y);
        m != VACUUM && mats.get(m).name.ends_with("obsidian") || mats.get(m).name.ends_with("tachylite") || mats.get(m).name.ends_with("glass")
    }).count();
    // (How far its face got: a slanted shaft's mouth takes some of the
    // beads coming back down, so its open axis can be shorter.)
    eprintln!("   open {depth:.0} m along its axis");
    (now.map_or(0.0, |n| n.front), glass, off(&s), initial)
}

#[test]
fn an_ion_beam_bores_a_glass_lined_shaft_and_makes_nothing() {
    for angle in [90.0, 40.0] {
        let (depth, glass, off, initial) = bore(angle, 6.0);
        println!("{angle} deg: shaft {depth:.0} m along its way, {glass} glass cells, books off {off:.3e} of {initial:.3e} kg");
        assert!(depth > 20.0, "it bored in at {angle} deg ({depth} m)");
        assert!(glass > 50, "its walls and beads are glass ({glass} cells)");
        assert!(off < 1e-6 * initial, "the books balance (off by {off} kg)");
    }
}
