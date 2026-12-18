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

/// The spectacle lever's factors for the devices and the parts engine (once a frame, before
/// the Accumulators are built).
pub fn set_levers() {
    use dft_sim::spectacle::Part;
    let sp = |p: Part| crate::tune::spectacle(p);
    crate::acc_devices::set_spectacle([sp(Part::AccDrips), sp(Part::AccArches), sp(Part::AccAnnihilation), sp(Part::AccSwallow), sp(Part::AccStamp), sp(Part::AccLash), sp(Part::AccBirth), sp(Part::AccStrain)]);
    crate::acc_devices::set_entry([crate::tune::unreal(Part::AccEntry), sp(Part::AccWake)]);
    crate::acc_devices::set_parts_lever([sp(Part::AccFlow), sp(Part::AccCascade), sp(Part::AccToken), sp(Part::AccWave)]);
}

/// One Accumulator's blocks, lights and what it gives off, built apart (on any thread).
pub struct Built {
    pub pos: Vec<[f32; 3]>,
    pub col: Vec<[f32; 4]>,
    pub lights: Vec<(f64, f64, f64, [f32; 3], f32)>,
    pub puffs: crate::energy_art::Puffs,
    pub quads: usize,
}

#[allow(clippy::too_many_arguments)]
pub fn build(scr: &crate::machines::Screen, v: &crate::view::View, a: &dft_sim::swarm::AccView, now: f64, real_t: f64, lc: [f32; 3], lamp: f32, ground: &(dyn Fn((f64, f64)) -> (f64, f64) + Sync)) -> Built {
    // (Its buffers taken from a pool and given back once laid: fresh ones each frame were 10 MB
    // of new memory an Accumulator, and the system's page faults ran them one at a time.)
    let (pos, col) = POOL.lock().unwrap().pop().unwrap_or_default();
    let mut b = Built { pos, col, lights: Vec::new(), puffs: crate::energy_art::Puffs::default(), quads: 0 };
    let t0 = std::time::Instant::now();
    b.quads = crate::energy_art::draw(scr, &|x, y| v.to_screen(x, y), a, crate::energy_art::ACC_SEED, None, now, real_t, lc, lamp, &mut b.pos, &mut b.col, &mut b.lights, &mut b.puffs, Some(ground));
    if dft_sim::flag!("DFT_DRAWPROF") {
        eprintln!("accone: {:.2} ms, {} quads", t0.elapsed().as_secs_f64() * 1000.0, b.quads);
    }
    b
}

/// The Accumulators' own drawing threads (the simulation keeps the shared pool busy).
pub fn draw_pool() -> &'static rayon::ThreadPool {
    static POOL: std::sync::LazyLock<rayon::ThreadPool> = std::sync::LazyLock::new(|| rayon::ThreadPoolBuilder::new().num_threads(8).thread_name(|i| format!("acc-draw-{i}")).build().expect("the Accumulators' drawing pool"));
    &POOL
}

/// Buffers for building Accumulators, kept from frame to frame.
#[allow(clippy::type_complexity)]
static POOL: std::sync::Mutex<Vec<(Vec<[f32; 3]>, Vec<[f32; 4]>)>> = std::sync::Mutex::new(Vec::new());

/// Give a built Accumulator's buffers back once its blocks are laid.
pub fn give_back(mut pos: Vec<[f32; 3]>, mut col: Vec<[f32; 4]>) {
    pos.clear();
    col.clear();
    let mut p = POOL.lock().unwrap();
    if p.len() < 64 {
        p.push((pos, col));
    }
}

/// Pour what one Accumulator gave off into the fluid smoke (on the main thread, in order).
pub fn pour(v: &crate::view::View, a: &dft_sim::swarm::AccView, now: f64, real_t: f64, puffs: &crate::energy_art::Puffs) {
    let on = |x: f64, y: f64| {
        let sp = v.to_screen(x, y);
        sp.x.abs() < v.w as f32 * 0.6 + 200.0 && sp.y.abs() < v.h as f32 * 0.6 + 200.0
    };
    for (k, &(x, y, side, amount, soot, steam)) in puffs.smoke.iter().enumerate() {
        if on(x, y) && due((a.id, k), real_t, 6.0) {
            crate::smoke::stack_full(x, y, now, amount, side, soot, steam);
        }
    }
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
}

/// Air the devices push (the black hole drawing smoke in), once a frame after all are built.
pub fn pour_movers(v: &crate::view::View) {
    let on = |x: f64, y: f64| {
        let sp = v.to_screen(x, y);
        sp.x.abs() < v.w as f32 * 0.6 + 200.0 && sp.y.abs() < v.h as f32 * 0.6 + 200.0
    };
    // (Light the devices take away: the black hole's dark flash.)
    for (x, y, r_in, r_out, f) in crate::acc_devices::take_dims() {
        crate::fx::dim(x, y, r_in, r_out, f);
    }
    for (at, r, vel) in crate::acc_devices::take_movers() {
        if on(at.0, at.1) {
            // (Three times a crowd's drag: the black hole's arms and jets kept among the strongest
            // pushes when the scene is busy, where they were the first dropped (the performance
            // critic, 18 Dec).)
            crate::smoke::mover(crate::smoke::Mover { at, r, vel, rate: 3.0 });
        }
    }
}
