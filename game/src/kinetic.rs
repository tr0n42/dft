//! A kinetic strike coming in (src/units/kinetic.rs), drawn by the game's
//! clock from what the simulation says (`Sim::strikes`: where it hits, its
//! way down, when): the spotter's mark blinking on the target while it is
//! on its way; the projectile itself coming down at its angle, a glowing
//! head; and the trail it leaves through the air, white-hot at its head,
//! cooling through orange to grey smoke and thinning away over a few
//! seconds (on a body with no air, only a faint streak, gone at once).
//! In the world's own blocks (look.rs), fading in and out (look rule 8).
use crate::paint::Ground;
use crate::view::View;
use dft_sim::swarm::Incoming;
use std::sync::Mutex;

/// The strikes being shown, kept from frame to frame.
pub static SHOWN: Mutex<Vec<Incoming>> = Mutex::new(Vec::new());

/// The world before let go (a save loaded, a new body): the strikes shown.
pub fn forget() {
    SHOWN.lock().unwrap_or_else(|e| e.into_inner()).clear();
}

/// How long the spotter's mark shows before it hits (s), at most.
const MARK_S: f64 = 6.0;
/// How long its trail through the air lasts after it has passed (s), with
/// air and without.
const TRAIL_S: f64 = 4.0;
const TRAIL_BARE_S: f64 = 0.35;
/// How high up its trail is drawn from (m over the ground), at most.
const TRAIL_TOP_M: f64 = 40_000.0;

/// What a spotter drone marks for each strike on its way (units.rs
/// `spotters`).
pub fn targets() -> Vec<crate::units::SpotTarget> {
    SHOWN
        .lock()
        .unwrap()
        .iter()
        .map(|s| {
            let id = dft_sim::noise::hash((s.ground.0 * 4.0) as i64 as u64, (s.ground.1 * 4.0) as i64, (s.t_hit * 10.0) as i64, 0x5907);
            let reach = (60.0 + 40.0 * s.imp.kt().max(0.001).cbrt()).min(1500.0);
            // (Over the 45 degree ejecta curtain; its rings out to the rim of
            // the crater the sim works out for it (`Incoming::rim_m`: the
            // accuracy critic, round four), or, unknown, Collins' gravity
            // crater's rim, some 77 m for 1 kt, as the yield to the 0.26.)
            crate::units::SpotTarget { id, ground: s.ground, heading: s.imp.heading, angle_deg: s.imp.angle_deg, t_from: s.t_hit - crate::units::SPOT_LEAD_S, t_lase: s.t_hit - 1.6, t_hit: s.t_hit, t_laser_off: s.t_hit + 0.3, t_end: s.t_hit + 0.4, reach, elev_deg: 60.0, dist_m: (1.1 * reach).max(160.0), mark_m: if s.rim_m > 0.0 { s.rim_m } else { 77.0 * s.imp.kt().max(1e-4).powf(0.26) }, shock_m: 3.0, pulse_s: 0.0, air: s.air }
        })
        .collect()
}

/// Takes newly called strikes, drops those long done.
pub fn take(new: Vec<Incoming>, now: f64) {
    let mut s = SHOWN.lock().unwrap();
    s.retain(|i| now - i.t_hit < TRAIL_S + 1.0 && now > i.t_hit - 600.0);
    for i in new {
        if s.len() < 64 {
            s.push(i);
        }
    }
}

/// Draws the strikes on their way and their trails, at game time `now`.
pub fn draw(v: &View, now: f64, gr: &Ground) {
    let list = SHOWN.lock().unwrap().clone();
    if list.is_empty() {
        return;
    }
    let grid = crate::look::grid_m(v);
    let (l, b, r, t) = v.bounds();
    for (n, s) in list.iter().enumerate() {
        let to_hit = s.t_hit - now;
        let seed = dft_sim::noise::hash((s.ground.0 * 4.0) as i64 as u64, (s.ground.1 * 4.0) as i64, (s.t_hit * 10.0) as i64, 0x41C0 + n as u64);
        let speed = s.imp.speed_mps.max(1.0);
        // (Its mark is the spotter drone's (units.rs `spotters`): until 10 Dec
        // a red blinking diamond here too, two marks for one strike.)
        // Where along its way it is: `d` m back up its path from where it
        // hits (0 once it has).
        let d_head = (to_hit * speed).max(0.0);
        // (Its head from beyond anything the view can show, however big the body (Benjamin, 21
        // Dec: "ensure that all orbital entities spawn offscreen and enter view"): it came into
        // being 30-40 km up its way, on screen zoomed out over a big body.)
        let gr0 = s.ground.0.hypot(s.ground.1);
        let top = TRAIL_TOP_M.min(speed * (TRAIL_S + MARK_S)).max(crate::energy_art::spawn_r().map_or(0.0, |r| (r - gr0).max(0.0) * 1.5));
        if d_head > top {
            continue;
        }
        let trail_s = if s.air { TRAIL_S } else { TRAIL_BARE_S };
        // The part of its path on screen.
        let back = (-s.way.0, -s.way.1);
        let at = |d: f64| (s.ground.0 + back.0 * d, s.ground.1 + back.1 * d);
        let (w, _) = s.imp.size_m();
        // Its trail: how wide (a share of how fast and big it is, at least
        // a block), and blocks along it every so often.
        let wide = (w * 6.0 + 2.0e-4 * speed).max(grid);
        let step = (wide * 0.6).max(grid);
        // (Once it has hit, all of it ages on.)
        let after = (-to_hit).max(0.0);
        if after > trail_s {
            continue;
        }
        let d_far = (d_head + speed * (trail_s - after)).min(top);
        let n_steps = (((d_far - d_head) / step) as u64).min(4_000);
        for k in 0..=n_steps {
            let d = d_head + k as f64 * step;
            // How long since it passed here (s).
            let since = (d - d_head) / speed + after;
            // Wavering and spreading as it ages (the air churning).
            let wob = wide * (0.3 + 2.5 * since) * (dft_sim::noise::value(seed ^ 0x7A11, d / (8.0 * wide), since * 0.7) - 0.5);
            let p0 = at(d);
            let p = (p0.0 + s.way.1 * wob, p0.1 - s.way.0 * wob);
            if p.0 < l - wide || p.0 > r + wide || p.1 < b - wide || p.1 > t + wide || (gr.under)(p.0, p.1) {
                continue;
            }
            let q = since / trail_s;
            if q >= 1.0 {
                continue;
            }
            // Hot at its head, cooling to smoke; widening as it goes.
            // (White-hot for a moment, orange and red within a second, then
            // grey smoke: a share of the way down FIRE by how far it has
            // cooled, quickly at first.)
            let (pal, cq) = if s.air { (&crate::look::FIRE, 0.05 + 0.92 * (since / 1.2).min(1.0).sqrt()) } else { (&crate::look::STEAM, 0.2 + 0.6 * q) };
            let a = (crate::look::envelope(since, trail_s, 0.0, 0.8 * trail_s) * if s.air { 0.95 } else { 0.5 }) as f32;
            let up = {
                let dd = p.0.hypot(p.1).max(1.0);
                (p.0 / dd, p.1 / dd)
            };
            let fm = crate::look::fine_m(v, n_steps as f64 + 1.0, wide * (1.0 + 3.0 * q), 60_000.0);
            crate::look::puff(v, p, wide * (1.0 + 3.0 * q), fm, up, pal, cq, a, seed ^ k, gr.under);
        }
        // Once in, its head boring down its channel, white-hot, lighting the
        // rock round it, until it stops and breaks up (as the simulation
        // has it: src/units/kinetic.rs; fractions of a second, seen slowed
        // down).
        if to_hit <= 0.0 {
            let bore = s.imp.bore_mps(2_700.0).max(1.0);
            let len = s.imp.penetration_m(2_700.0);
            let d = -to_hit * bore;
            if d < len {
                let p = (s.ground.0 + s.way.0 * d, s.ground.1 + s.way.1 * d);
                let hm = (w * 2.0).max(grid * 2.0);
                crate::paint::cell_block_over(v, p.0, p.1, hm, [1.0, 1.0, 0.9, 1.0]);
                crate::fx::emit(p.0, p.1, w * 15.0 + 40.0, [255.0, 220.0, 170.0], 2.0);
            }
        }
        // Its head, white-hot, lighting what is round it.
        if to_hit > 0.0 {
            let p = at(d_head);
            if p.0 > l - 50.0 && p.0 < r + 50.0 && p.1 > b - 50.0 && p.1 < t + 50.0 {
                let hm = (w * 2.0).max(grid * 2.0);
                crate::paint::cell_block_over(v, p.0, p.1, hm, [1.0, 1.0, 0.95, 1.0]);
                if s.air {
                    crate::fx::emit(p.0, p.1, wide * 20.0 + 30.0, [255.0, 230.0, 200.0], 1.5);
                }
            }
        }
    }
}
