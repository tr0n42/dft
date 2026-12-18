//! The Accumulator on screen (the simulation's units/accumulator.rs): drawn
//! block by block onto the world's grid by energy_art.rs (shared with the
//! machine viewer); here, what only the game does: its stacks' smoke, the
//! heart's steam and its footfalls' dust, poured into the fluid smoke while
//! in view (the performance critic: never a grid held for good).

use std::collections::HashMap;

pub use crate::energy_art::pose;

/// Whether `key`'s puff is due (at most `per_s` a second).
fn due(key: (u32, usize), real_t: f64, per_s: f64) -> bool {
    static LAST: std::sync::LazyLock<std::sync::Mutex<HashMap<(u32, usize), f64>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    let mut m = LAST.lock().unwrap();
    let last = m.entry(key).or_insert(-1.0);
    if real_t - *last >= 1.0 / per_s || real_t < *last {
        *last = real_t;
        true
    } else {
        false
    }
}

/// Draw an accumulator into the drones' blocks and pour what it gives off.
#[allow(clippy::too_many_arguments)]
pub fn draw(scr: &crate::machines::Screen, v: &crate::view::View, a: &dft_sim::swarm::AccView, now: f64, real_t: f64, lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, lights: &mut Vec<(f64, f64, f64, [f32; 3], f32)>, ground: &dyn Fn((f64, f64)) -> (f64, f64)) -> usize {
    use dft_sim::spectacle::Part;
    let sp = |p: Part| crate::tune::spectacle(p);
    crate::acc_devices::set_spectacle([sp(Part::AccDrips), sp(Part::AccArches), sp(Part::AccAnnihilation), sp(Part::AccSwallow), sp(Part::AccStamp)]);
    crate::acc_devices::set_entry([crate::tune::unreal(Part::AccEntry), sp(Part::AccWake)]);
    crate::acc_devices::set_parts_lever([sp(Part::AccFlow), sp(Part::AccCascade), sp(Part::AccToken), sp(Part::AccWave)]);
    let mut puffs = crate::energy_art::Puffs::default();
    let q = crate::energy_art::draw(scr, &|x, y| v.to_screen(x, y), a, crate::energy_art::ACC_SEED, None, now, real_t, lc, lamp, pos, col, lights, &mut puffs, Some(ground));
    let on = |x: f64, y: f64| {
        let sp = v.to_screen(x, y);
        sp.x.abs() < v.w as f32 * 0.6 + 200.0 && sp.y.abs() < v.h as f32 * 0.6 + 200.0
    };
    for (k, &(x, y, side, amount, soot, steam)) in puffs.smoke.iter().enumerate() {
        if on(x, y) && due((a.id, k), real_t, 6.0) {
            crate::smoke::stack_full(x, y, now, amount, side, soot, steam);
        }
    }
    // (Fire into the fluid: the furnace's flames, the entry's wake and its
    // fireball.)
    for (k, fp) in puffs.fire.iter().enumerate() {
        if on(fp.at.0, fp.at.1) && due((a.id, 200 + k), now, fp.per_s) {
            crate::smoke::fire(fp, now);
        }
    }
    for (k, &(x, y, size)) in puffs.dust.iter().enumerate() {
        if on(x, y) && due((a.id, 100 + k), real_t, 4.0) {
            crate::smoke::foot_dust(x, y, now, size);
        }
    }
    // (Air its device pushes: the black hole drawing smoke in.)
    for (at, r, vel) in crate::acc_devices::take_movers() {
        if on(at.0, at.1) {
            crate::smoke::mover(crate::smoke::Mover { at, r, vel, rate: 1.0 });
        }
    }
    q
}
