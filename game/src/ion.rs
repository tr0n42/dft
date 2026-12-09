//! The ion cannon on screen (src/units/ion.rs), by the game's clock from
//! what the simulation says: designed with the three critics
//! (docs/critiques/2026-12-09-ion-design/).
//!
//! - **Precharge** (about a second): the air channel lights faintly along
//!   the beam's path, a stepped column of blocks.
//! - **Hit:** the beam's front drops from the sky to the ground in a few
//!   frames; at first contact a flash and a crown of sparks (the ring of
//!   dust is the simulation's surge, drawn by flow.rs).
//! - **Firing,** in pulses: the beam a column of ION blocks from the top of
//!   the sky down its shaft to the face, white only at the face, at most
//!   three-quarters opaque in the air, crackling block by block; a sheath
//!   round it; each pulse swells it a step or two and eases back (never
//!   off: build critics, 9 Dec, "nothing blinks"); it lights its shaft.
//! - **Plume:** each pulse lets go a thermal at the mouth, fire cooling to
//!   dust, rising upright on its own and left behind where it was let go.
//! - **End:** the beam is pinched off from the top down; the plume drifts
//!   on and thins.
//! The beam is drawn as the kinetic trail is: a chain of `look::puff` on the
//! world's grain, clipped by the ground (open cells only below it).
use crate::paint::Ground;
use crate::view::View;
use dft_sim::swarm::{IonEvent, IonEventKind, IonNow, IonShow};
use std::sync::Mutex;

struct State {
    shows: Vec<IonShow>,
    now: Vec<IonNow>,
    /// When each beam ended (game s), by id.
    ended: Vec<(u64, f64)>,
    /// The thermals its pulses have let go at the mouth, and how many each
    /// beam has let go so far (by id).
    thermals: Vec<Thermal>,
    let_go: Vec<(u64, u32)>,
    /// Blobs of molten rock flung out of the mouth.
    blobs: Vec<Blob>,
}

/// A blob of molten rock flung out of the mouth with each pulse, arcing
/// down onto the slopes and cooling as it flies (cinematic critic, round
/// two: the crown's 1 m droplets were fainter than the stars; Benjamin:
/// "lots of material blasting out"). On screen only: the simulation's own
/// droplets land as the glass they are.
#[derive(Clone, Copy)]
struct Blob {
    from: (f64, f64),
    vel: (f64, f64),
    born: f64,
    /// Its size in blocks across (2 to 4).
    n: i32,
    seed: u64,
    /// The smoke it drags through the plume: how many puffs so far, their
    /// size (m) and their plume's grain.
    trail: u32,
    r_trail: f64,
    grain: f64,
}

/// How long a blob may fly (s).
const BLOB_S: f64 = 25.0;

/// A bubble of hot vapour and dust a pulse lets go at the mouth (critics,
/// 9 Dec: a plume that rises on its own, upright whatever the beam's
/// slant, and stays where it was let go as a sweep moves on).
#[derive(Clone, Copy)]
struct Thermal {
    at: (f64, f64),
    born: f64,
    r: f64,
    seed: u64,
    /// Thrown out sideways at first (m/s along the ground, signed), and how
    /// buoyant (1 the column's middle; less for the side lobes; little for
    /// the runners along the ground).
    side_v: f64,
    buoy: f64,
    /// Thrown upward at first (m/s), slowing over a few seconds.
    up_v: f64,
    /// How long it lasts (s).
    life: f64,
    /// The whole plume's reach (m), which sets the size of its blocks: the
    /// same for every thermal of a beam, so they share one grid (art
    /// critic, round two: a mosaic of grains).
    grain: f64,
}

static STATE: Mutex<State> = Mutex::new(State { shows: Vec::new(), now: Vec::new(), ended: Vec::new(), thermals: Vec::new(), let_go: Vec::new(), blobs: Vec::new() });

/// How long its shaft glows after it ends, cooling (s).
const AFTERGLOW_S: f64 = 7.0;
/// How long the mouth keeps breathing a thinning stem after the beam
/// ends (s).
const STEM_S: f64 = 8.0;
/// The reach of a beam's whole plume from its pulses' thermals' size
/// (m): how high the middle ones rise and how wide they grow in their
/// life.
fn plume_grain(r0: f64) -> f64 {
    let rise = 1.3 * (9.8 * r0).sqrt() * THERMAL_S * (1.0 + THERMAL_S / 20.0).sqrt();
    (r0 + 0.25 * rise) * 1.2
}

/// How long a thermal lasts (s).
const THERMAL_S: f64 = 40.0;

/// How long a beam's plume is still drawn after it ends (s).
const AFTER_S: f64 = 40.0;
/// How high its column is drawn (m along its way back up, at most).
const TOP_M: f64 = 6000.0;
const PRECHARGE_S: f64 = 1.0;
/// How long its front takes to drop from the sky (s), and to be pinched
/// off from the top at the end.
const DROP_S: f64 = 0.15;
const PINCH_S: f64 = 0.3;

/// Takes what the simulation said this frame: new beams, each beam's foot
/// now, and what they did (flashes and sparks go out at once).
pub fn take(shows: Vec<IonShow>, now_list: Vec<IonNow>, events: Vec<IonEvent>, now: f64) {
    let mut st = STATE.lock().unwrap();
    for s in shows {
        if st.shows.len() < 32 {
            st.shows.push(s);
        }
    }
    if !now_list.is_empty() {
        for n in now_list {
            if let Some(o) = st.now.iter_mut().find(|o| o.id == n.id) {
                *o = n;
            } else {
                st.now.push(n);
            }
            if n.done && !st.ended.iter().any(|e| e.0 == n.id) {
                st.ended.push((n.id, now));
            }
        }
    }
    for e in events {
        let up = up_of(e.at);
        let mouth = (e.at.0 + up.0 * 2.0, e.at.1 + up.1 * 2.0);
        let w = e.size as f64;
        match e.kind {
            IonEventKind::Contact => {
                crate::fx::spark(mouth.0, mouth.1, 80, pal255(&crate::look::ION, 0.2), 60.0);
                crate::fx::spark(mouth.0, mouth.1, 40, pal255(&crate::look::FIRE, 0.3), 40.0);
                crate::fx::emit(mouth.0, mouth.1, 30.0 * w + 120.0, pal255(&crate::look::ION, 0.2), 3.0);
            }
            IonEventKind::Pulse => {
                crate::fx::spark(mouth.0, mouth.1, 14, pal255(&crate::look::FIRE, 0.25), 35.0);
                crate::fx::emit(mouth.0, mouth.1, 15.0 * w + 60.0, pal255(&crate::look::ION, 0.2), 2.2);
            }
            IonEventKind::Steam => {
                for _ in 0..(8.0 + (e.size as f64).sqrt() * 2.0).min(40.0) as usize {
                    crate::fx::dust(mouth.0, mouth.1, pal255(&crate::look::STEAM, 0.1), 25.0, 4.0 * w + 6.0, 4.0);
                }
            }
            IonEventKind::End => {}
        }
    }
    let keep: Vec<u64> = st.shows.iter().filter(|s| st.ended.iter().find(|e| e.0 == s.id).is_none_or(|e| now - e.1 < AFTER_S)).map(|s| s.id).collect();
    st.shows.retain(|s| keep.contains(&s.id));
    st.now.retain(|n| keep.contains(&n.id));
    st.ended.retain(|e| keep.contains(&e.0));
    st.let_go.retain(|e| keep.contains(&e.0));
    st.thermals.retain(|h| now - h.born < h.life);
    st.blobs.retain(|b| now - b.born < BLOB_S);
}

/// What a spotter drone marks for each beam (units.rs `spotters`): from a
/// little before its precharge until it ends.
pub fn targets(now: f64) -> Vec<crate::units::SpotTarget> {
    let st = STATE.lock().unwrap();
    st.shows
        .iter()
        .map(|s| {
            let end = st.ended.iter().find(|e| e.0 == s.id).map_or(s.t_on + s.beam.dur_s, |e| e.1).max(now.min(s.t_on));
            let reach = (150.0 + 12.0 * s.beam.width_m).min(1500.0);
            crate::units::SpotTarget { id: s.id, ground: s.entry, heading: s.beam.heading, angle_deg: s.beam.angle_deg, t_from: s.t_pre - 3.0, t_lase: s.t_pre - 1.5, t_end: end, reach }
        })
        .collect()
}

/// What a pulse lets go at the mouth (Benjamin, 9 Dec: "bifurcated, or at
/// least more outward ejection on the sides... lots of material blasting
/// out", then "far more chaotic... a lot of material would be caught up in
/// the smoke, disrupting it, and making it go in all kinds of directions",
/// against the beam's order): molten blobs flung out either side, the
/// column's middle knocked about, a spray of thermals thrown every which
/// way at their own speeds, sizes and buoyancy, and every other pulse a
/// pair running out low along the ground. A wider beam heaves a broader,
/// lower plume and bigger blobs; now and then a pulse bursts bigger and
/// lopsided (cinematic critic, round three: width barely showed, and every
/// pulse was the same). `big` scales it all (the last exhale at switch-off).
#[allow(clippy::too_many_arguments)]
fn pulse_out(s: &IonShow, i: u32, now: f64, entry: (f64, f64), up: (f64, f64), w: f64, grid: f64, k_plume: f64, big: f64, th: &mut Vec<(u64, u32, Thermal)>, bl: &mut Vec<Blob>) {
    let seed = s.id;
    let rnd = |k: i64| dft_sim::noise::unit(dft_sim::noise::hash(seed, i as i64, k, 0x7E4));
    let e_pulse = s.beam.power_gw * 1e9 * s.beam.period_s.max(0.2) * s.beam.duty.clamp(0.05, 1.0);
    let wk = (s.beam.width_m / 6.0).max(0.2);
    let r_base = (6.0 * (e_pulse / 1e11).cbrt() * k_plume * wk.powf(0.3)).clamp(6.0, 220.0);
    // (One grain for the whole plume, from its ordinary pulses.)
    let grain = plume_grain(r_base);
    let burst = big > 1.0 || rnd(200) < 0.18;
    let bm = if big > 1.0 { big } else if burst { 1.7 } else { 1.0 };
    let lop = if rnd(201) < 0.5 { -1.0 } else { 1.0 };
    let r0 = r_base * bm.sqrt();
    let jit = (rnd(0) - 0.5) * w;
    let base = (entry.0 + up.0 * (r0 * 0.5) + up.1 * jit, entry.1 + up.1 * (r0 * 0.5) - up.0 * jit);
    let sd = seed ^ ((i as u64) << 20);
    let vs = (9.8 * r0).sqrt();
    let along = (-up.1, up.0);
    // How flat and broad (a wide beam), from 0 to 1.
    let broad = (wk.ln() / 10f64.ln()).clamp(0.0, 1.0);
    let k_spray = crate::tune::spectacle(dft_sim::spectacle::Part::IonSpray);
    let nb = ((6.0 + 3.0 * wk.sqrt()) * bm).min(30.0) as i64;
    for k in 0..nb {
        let sg = if burst && rnd(41 + k) < 0.75 { lop } else if k % 2 == 0 { -1.0 } else { 1.0 };
        let a = (20.0 + 45.0 * rnd(40 + k)).to_radians();
        let sp = (40.0 + 70.0 * rnd(60 + k)) * k_spray;
        let vel = (up.0 * a.cos() * sp + along.0 * sg * a.sin() * sp, up.1 * a.cos() * sp + along.1 * sg * a.sin() * sp);
        let n = 2 + (rnd(80 + k) * 3.0) as i32 + (wk / 4.0).min(3.0) as i32;
        bl.push(Blob { from: (entry.0 + up.0 * 2.0, entry.1 + up.1 * 2.0), vel, born: now + 0.15 * rnd(90 + k), n, seed: sd ^ (k as u64) << 8, trail: 0, r_trail: (0.3 * r0).max(5.0 * grid), grain });
    }
    th.push((s.id, i, Thermal { at: base, born: now, r: r0, seed: sd, side_v: (rnd(30) - 0.5) * vs + if burst { lop * vs } else { 0.0 }, buoy: 1.0 - 0.4 * broad, up_v: vs * rnd(31), life: THERMAL_S, grain }));
    let n_spray = ((4.0 + rnd(32) * 4.0) * bm.sqrt()) as i64;
    for k in 0..n_spray {
        let sg = if burst && rnd(99 + k) < 0.7 { lop } else if (k + i as i64) % 2 == 0 { -1.0 } else { 1.0 };
        let a = (10.0 + 25.0 * broad + (70.0 - 25.0 * broad) * rnd(100 + k)).to_radians();
        let sp = vs * (1.5 + 3.0 * rnd(110 + k));
        th.push((s.id, i, Thermal { at: base, born: now, r: r0 * (0.35 + 0.55 * rnd(120 + k)), seed: sd ^ (0x10B0 + k as u64), side_v: sg * sp * a.sin(), buoy: (0.15 + 0.65 * rnd(130 + k)) * (1.0 - 0.4 * broad), up_v: sp * a.cos(), life: (0.5 + 0.4 * rnd(140 + k)) * THERMAL_S, grain }));
    }
    if i % 2 == 0 || big > 1.0 {
        for (k, sg) in [(3, -1.0), (4, 1.0)] {
            let v = sg * vs * (2.6 + 1.0 * rnd(k)) * (1.0 + 0.6 * broad);
            let low = (entry.0 + up.0 * (0.35 * r0), entry.1 + up.1 * (0.35 * r0));
            th.push((s.id, i, Thermal { at: low, born: now, r: 0.5 * r0 * (1.0 + broad), seed: sd ^ (0x2B0 + k as u64), side_v: v, buoy: 0.12, up_v: 0.0, life: 0.5 * THERMAL_S, grain }));
        }
    }
}

/// How strong a beam is this moment: each pulse eases up to full and back
/// to half (never off).
fn pulse_of(s: &IonShow, now: f64) -> f64 {
    let per = s.beam.period_s.max(0.05);
    let duty = s.beam.duty.clamp(0.05, 1.0);
    if duty >= 0.999 {
        1.0
    } else {
        let ph = ((now - s.t_on).max(0.0) / per).fract() * per;
        0.5 + 0.5 * crate::look::envelope(ph, duty * per, 0.25 * duty * per, 0.35 * duty * per)
    }
}

/// A palette's step at `q`, 0-255 (for sparks and lights).
fn pal255(p: &crate::look::Palette, q: f64) -> [f32; 3] {
    let c = p.at(q);
    [c[0] * 255.0, c[1] * 255.0, c[2] * 255.0]
}

fn up_of(p: (f64, f64)) -> (f64, f64) {
    let d = p.0.hypot(p.1).max(1.0);
    (p.0 / d, p.1 / d)
}

/// Draws the beams, at game time `now`.
pub fn draw(v: &View, now: f64, gr: &Ground) {
    let mut st = STATE.lock().unwrap();
    if st.shows.is_empty() && st.thermals.is_empty() {
        return;
    }
    let grid = crate::look::grid_m(v);
    let (l, b, r, t) = v.bounds();
    let k_beam = crate::tune::spectacle(dft_sim::spectacle::Part::IonBeam);
    let k_plume = crate::tune::spectacle(dft_sim::spectacle::Part::IonPlume);
    let k_contact = crate::tune::spectacle(dft_sim::spectacle::Part::IonContact);
    let seen = |p: (f64, f64), m: f64| !(p.0 < l - m || p.0 > r + m || p.1 < b - m || p.1 > t + m);
    // The thermals: rising on their own (fast at first, slowing), growing,
    // fire cooling to dust, breaking up and thinning out.
    // (Drawn first, so the beam shows over and through them; each one's
    // middle, reach and opacity kept for the light through the smoke.)
    let (mut pos, mut col) = (Vec::new(), Vec::new());
    // Each thermal's middle and reach this frame: where the beam lights
    // its smoke (below, through the one light pass).
    let mut smoke: Vec<((f64, f64), f64)> = Vec::new();
    // The beams firing (or just ended, dying away over a second), each
    // lighting the knots of its smoke it passes through: lights at their
    // middles, not along its own line (cinematic and art critics, round
    // three: lights along the beam drew a lit tube round it).
    let beams: Vec<((f64, f64), (f64, f64), f64, f64)> = st
        .shows
        .iter()
        .filter_map(|s| {
            if now < s.t_on {
                return None;
            }
            let fade = st.ended.iter().find(|e| e.0 == s.id).map_or(1.0, |e| crate::look::envelope(now - e.1, 1.2, 0.0, 1.2));
            if fade <= 0.0 {
                return None;
            }
            let (entry, way) = st.now.iter().find(|n| n.id == s.id).map_or((s.entry, s.way), |n| (n.entry, n.way));
            let glow = (0.55 + 0.35 * (s.beam.width_m / 6.0).max(0.2).sqrt().min(3.0)) * (0.55 + 0.45 * pulse_of(s, now)) * fade;
            Some((entry, way, s.beam.width_m * k_beam, glow))
        })
        .collect();
    for h in &st.thermals {
        let age = now - h.born;
        if !(0.0..h.life).contains(&age) {
            continue;
        }
        let up = up_of(h.at);
        let along = (-up.1, up.0);
        // (A buoyant thermal rises at about sqrt(g r) and widens a quarter
        // of the way it has risen: Morton, Taylor and Turner. Hot vapour of
        // some 1e13 W makes a plume kilometres high: build accuracy critic.
        // Those thrown out sideways slow over a few seconds, then rise.)
        let rise = h.buoy * 1.3 * (9.8 * h.r).sqrt() * age * (1.0 + age / 20.0).sqrt() + h.up_v * 3.0 * (1.0 - (-age / 3.0).exp());
        // Each one torn about on its own path by the debris in it (Benjamin,
        // 9 Dec: "far more chaotic... a lot of material would be caught up
        // in the smoke, disrupting it, and making it go in all kinds of
        // directions"): a slow wander, growing as it does.
        let wander = 0.45 * (h.r + 0.25 * rise) * (age / 3.0).min(1.0);
        let wu = (dft_sim::noise::value(h.seed ^ 0x3A1, age * 0.22, 0.0) - 0.5) * 2.0 * wander;
        let ww = (dft_sim::noise::value(h.seed ^ 0x3A2, age * 0.22, 5.0) - 0.5) * 1.2 * wander;
        let rise = rise + ww;
        let out = h.side_v * 4.0 * (1.0 - (-age / 4.0).exp()) + wu;
        let c = (h.at.0 + up.0 * rise + along.0 * out, h.at.1 + up.1 * rise + along.1 * out);
        let rr = h.r + 0.25 * rise + 0.15 * out.abs();
        smoke.push((c, rr));
        for &(entry, way, bw, glow) in &beams {
            let (ex, ey) = (c.0 - entry.0, c.1 - entry.1);
            let off = (ex * way.1 - ey * way.0).abs();
            let reach = rr + 2.0 * bw;
            if ex * way.0 + ey * way.1 < rr && off < reach {
                let knot = 1.0 - off / reach;
                let a = crate::look::envelope(age, h.life, 0.1, 0.6 * h.life);
                let ion = crate::look::ION.at(0.4);
                crate::fx::emit(c.0, c.1, 1.1 * rr, [ion[0] * 255.0, ion[1] * 255.0, ion[2] * 255.0], (glow * knot * a) as f32);
            }
        }
        if !seen(c, rr * 2.0) {
            continue;
        }
        let q = age / h.life;
        let cl = crate::look::Cloud {
            c,
            up,
            r: rr,
            // (Those that hang low go flat-bottomed: a lumpy skirt, not
            // round balls under the column.)
            tall: 1.0,
            low: if h.buoy < 0.6 { 0.45 } else { 0.85 },
            heat: (0.25 + age / 4.0).min(1.15),
            pal: &crate::look::FIRE,
            base: 0.25,
            rag: 0.8,
            holes: (q - 0.25).max(0.0) * 1.6,
            alpha: (0.85 * crate::look::envelope(age, h.life, 0.1, 0.6 * h.life)) as f32,
            seed: h.seed,
            t: now,
            // (Finer blocks than before: the art critic measured them at
            // 5-6 times the ground's grain.)
            // (The ground's grain: art critic, round three.)
            blocks: 90_000.0,
            grain_r: h.grain,
            churn_r: h.r,
        };
        crate::look::cloud(&mut pos, &mut col, v, &cl, gr.under);
    }
    // The blobs: thrown, falling under the pull, orange cooling to dark red
    // and then the dark of glass; gone where they meet the ground, with a
    // spit of sparks.
    let g = crate::tune::screen("ion_blob_pull", 9.81);
    let gm = grid.max(1.0);
    let mut landed = Vec::new();
    let mut trails: Vec<(usize, u32, Thermal)> = Vec::new();
    for (bi, b) in st.blobs.iter().enumerate() {
        let age = now - b.born;
        if age < 0.0 {
            continue;
        }
        let up = up_of(b.from);
        let p = (b.from.0 + b.vel.0 * age - up.0 * 0.5 * g * age * age, b.from.1 + b.vel.1 * age - up.1 * 0.5 * g * age * age);
        if age > 0.3 && (gr.under)(p.0, p.1) {
            landed.push(bi);
            crate::fx::spark(p.0, p.1, 3, pal255(&crate::look::FIRE, 0.35), 12.0);
            continue;
        }
        // (A puff of smoke left behind it every 0.8 s of its flight.)
        let due = (age / 0.8) as u32;
        if due > b.trail && age < 10.0 {
            trails.push((bi, due, Thermal { at: p, born: now, r: b.r_trail, seed: b.seed ^ ((due as u64) << 12), side_v: 0.0, buoy: 0.15, up_v: 0.0, life: 9.0, grain: b.grain }));
        }
        if !seen(p, 10.0) {
            continue;
        }
        let q = (age / 6.0).min(1.0);
        let side = (-up.1, up.0);
        for du in 0..b.n {
            for dw in 0..b.n {
                // (Rounded off at the corners of the bigger ones.)
                if b.n >= 3 && (du == 0 || du == b.n - 1) && (dw == 0 || dw == b.n - 1) {
                    continue;
                }
                let (ou, ow) = ((du as f64 - 0.5 * b.n as f64 + 0.5) * gm, (dw as f64 - 0.5 * b.n as f64 + 0.5) * gm);
                let c = (p.0 + side.0 * ou + up.0 * ow, p.1 + side.1 * ou + up.1 * ow);
                let jit = dft_sim::noise::unit(dft_sim::noise::hash(b.seed, du as i64, dw as i64, 0xB10B)) - 0.5;
                let col = crate::look::FIRE.at(0.2 + 0.45 * q + 0.15 * jit);
                crate::paint::cell_block_over(v, c.0, c.1, gm, [col[0], col[1], col[2], 1.0]);
            }
        }
        if q < 0.8 {
            crate::fx::emit(p.0, p.1, 6.0 * b.n as f64 * gm, pal255(&crate::look::FIRE, 0.35), (0.8 * (1.0 - q)) as f32);
        }
    }
    let mut new_blobs = Vec::new();
    let mut new_thermals = Vec::new();
    for s in &st.shows {
        let cur = st.now.iter().find(|n| n.id == s.id).copied();
        let ended = st.ended.iter().find(|e| e.0 == s.id).map(|e| e.1);
        let (entry, way, front, energy) = cur.map_or((s.entry, s.way, 0.0, 0.0), |n| (n.entry, n.way, n.front, n.energy_j));
        let up = up_of(entry);
        let seed = s.id;
        let w = (s.beam.width_m * k_beam).max(3.0 * grid);
        let step = (w * 0.6).max(grid);
        let pre = now >= s.t_pre && now < s.t_on;
        let firing = now >= s.t_on && ended.is_none();
        let pulse = pulse_of(s, now);
        // The part of its column that is lit now: from `d_top` (m along its
        // way: negative is up the beam from where it enters) to `d_end`.
        let mut d_top = -TOP_M;
        let mut d_end = front;
        if firing && now - s.t_on < DROP_S {
            let q = (now - s.t_on) / DROP_S;
            d_end = -TOP_M * (1.0 - q);
        }
        if let Some(te) = ended {
            let q = (now - te) / PINCH_S;
            if q >= 1.0 {
                d_end = f64::NEG_INFINITY;
            } else {
                d_top = -TOP_M + TOP_M * q;
            }
        }
        let at = |d: f64| (entry.0 + way.0 * d, entry.1 + way.1 * d);
        // The hit: the ground's first touch shakes the screen and lights
        // the hill for half a second (build critics, 9 Dec: the contact
        // was lost between frames).
        if now >= s.t_on && now - s.t_on < 0.6 {
            let q = (now - s.t_on) / 0.6;
            let k = (1.0 - q) * (1.0 - q);
            crate::fx::flash_now(0.0, (6.0 * k_contact.sqrt() * k) as f32);
            let mouth = (entry.0 + up.0 * (w + 4.0), entry.1 + up.1 * (w + 4.0));
            crate::fx::emit(mouth.0, mouth.1, 8.0 * w + 120.0, pal255(&crate::look::ION, 0.2), (3.0 * k) as f32);
        }
        if pre || firing || (ended.is_some() && d_end.is_finite()) {
            let a_pre = if pre { 0.25 * crate::look::envelope(now - s.t_pre, PRECHARGE_S, 0.3, 0.0) } else { 0.0 };
            let n = (((d_end - d_top) / step) as u64).min(6000);
            // (Its blocks sized by the puffs on screen, not those off it.)
            let n_seen = (0..=n).filter(|&k| seen(at(d_end - k as f64 * step), w * 3.0)).count() as f64;
            let fm = crate::look::fine_m(v, n_seen + 1.0, w, 60_000.0);
            let fm_sheath = crate::look::fine_m(v, n_seen + 1.0, w * 3.0, 60_000.0);
            for k in 0..=n {
                let d = d_end - k as f64 * step;
                if d < d_top {
                    break;
                }
                let p = at(d);
                if !seen(p, w * 3.0) {
                    continue;
                }
                // (Below the ground only where it is open: its shaft.)
                if d > 0.0 && !(gr.open)(p.0.floor() as i64, p.1.floor() as i64) {
                    continue;
                }
                // (Above where it enters, never over the ground: a slope.)
                let clip: &dyn Fn(f64, f64) -> bool = if d > 0.0 { &|_, _| false } else { gr.under };
                // Crackling block by block: each puff its own roll this
                // moment (four times a second), not the whole beam at once.
                let flick = dft_sim::noise::unit(dft_sim::noise::hash(seed, k as i64, (now * 4.0) as i64, 0x10C6));
                if pre {
                    crate::look::puff(v, p, w * 0.8, fm, up, &crate::look::ION, 0.55 + 0.15 * flick, a_pre as f32, seed ^ k, clip);
                    continue;
                }
                // White only at the face (its last width and a half); pale
                // blue up the shaft and the sky, a step paler between pulses.
                let face = d > d_end - 1.5 * w && d_end > 0.0;
                let core_q = if face { 0.05 * (1.0 - pulse) } else { 0.3 + 0.1 * flick + 0.2 * (1.0 - pulse) };
                let core_a = if face { 1.0 } else { 0.75 * (0.55 + 0.45 * pulse) };
                crate::look::puff(v, p, w * (0.8 + 0.2 * pulse), fm, up, &crate::look::ION, core_q, core_a as f32, seed ^ k, clip);
                // The sheath of ionised air round it (where there is air).
                if s.air && d < 0.0 {
                    let sa = (0.12 + 0.18 * pulse) * (0.7 + 0.3 * flick);
                    crate::look::puff(v, p, w * 3.0, fm_sheath, up, &crate::look::ION, 0.6 + 0.2 * flick, sa as f32, seed ^ k ^ 0x5EA7, gr.under);
                }
            }
            // Its light: over the mouth, at the face, and down its shaft,
            // lighting its own walls.
            if firing {
                let mouth = (entry.0 + up.0 * (w + 4.0), entry.1 + up.1 * (w + 4.0));
                crate::fx::emit(mouth.0, mouth.1, 3.0 * w + 30.0, pal255(&crate::look::ION, 0.25), (0.7 + 0.6 * pulse) as f32);
                let mut d = 0.0;
                let gap = (6.0 * w).max(30.0);
                while d < front {
                    let p = at(d);
                    if seen(p, 4.0 * w) {
                        let k = if d > front - 2.0 * w { 1.6 } else { 0.7 };
                        crate::fx::emit(p.0, p.1, 3.0 * w + 12.0, pal255(&crate::look::ION, 0.2), (k * (0.6 + 0.4 * pulse)) as f32);
                    }
                    d += gap;
                }
                let f = at(front);
                crate::fx::emit(f.0, f.1, 4.0 * w + 20.0, pal255(&crate::look::FIRE, 0.1), (1.4 * pulse) as f32);
                // A thermal let go at the mouth each pulse (or each period,
                // steady), as big as the energy a pulse puts in gives.
                let i = ((now - s.t_on) / s.beam.period_s.max(0.2)) as u32 + 1;
                let done = st.let_go.iter().find(|e| e.0 == s.id).map_or(0, |e| e.1);
                if i > done {
                    pulse_out(s, i, now, entry, up, w, grid, k_plume, 1.0, &mut new_thermals, &mut new_blobs);
                }
            }
        }
        // After it switches off, the shaft's mouth still breathes vapour for
        // a while: a thinning stem, so the plume stays tied to the ground
        // (cinematic critic, round two: it floated off as a balloon).
        if let Some(te) = ended {
            let after = now - te;
            // Its end (cinematic critic, round three: an end is a sequence):
            // one last, bigger exhale out of the mouth,
            if st.let_go.iter().find(|e| e.0 == s.id).map_or(0, |e| e.1) < 99_999 && after < 1.0 {
                pulse_out(s, 99_999, now, entry, up, w, grid, k_plume, 2.0, &mut new_thermals, &mut new_blobs);
            }
            // and its shaft glowing down all its depth as it cools, showing
            // how deep it dug.
            if after < AFTERGLOW_S {
                let q = after / AFTERGLOW_S;
                let c = crate::look::FIRE.at(0.15 + 0.6 * q);
                let gap = (6.0 * w).max(20.0);
                let mut d = 0.0;
                while d < front {
                    let p = at(d);
                    if seen(p, 4.0 * w + 30.0) {
                        crate::fx::emit(p.0, p.1, 2.5 * w + 14.0, [c[0] * 255.0, c[1] * 255.0, c[2] * 255.0], (1.3 * (1.0 - q) * (1.0 - q)) as f32);
                    }
                    d += gap;
                }
            }
            if after < STEM_S {
                let per = 0.6;
                let i = 100_000 + (after / per) as u32;
                let done = st.let_go.iter().find(|e| e.0 == s.id).map_or(0, |e| e.1);
                if i > done {
                    let e_pulse = s.beam.power_gw * 1e9 * s.beam.period_s.max(0.2) * s.beam.duty.clamp(0.05, 1.0);
                    let fade = 1.0 - after / STEM_S;
                    let grain = plume_grain((6.0 * (e_pulse / 1e11).cbrt() * k_plume).clamp(6.0, 150.0));
                    let r0 = (6.0 * (e_pulse / 1e11).cbrt() * k_plume * (0.25 + 0.4 * fade)).clamp(4.0, 90.0);
                    let base = (entry.0 + up.0 * (r0 * 0.6), entry.1 + up.1 * (r0 * 0.6));
                    new_thermals.push((s.id, i, Thermal { at: base, born: now, r: r0, seed: seed ^ ((i as u64) << 20), side_v: 0.0, buoy: 0.5 + 0.4 * fade, up_v: 0.0, life: 0.6 * THERMAL_S, grain }));
                }
            }
        }
        let _ = energy;
    }
    for (bi, due, h) in trails {
        st.blobs[bi].trail = due;
        if st.thermals.len() < 900 {
            st.thermals.push(h);
        }
    }
    for i in landed.into_iter().rev() {
        st.blobs.swap_remove(i);
    }
    if st.blobs.len() < 600 {
        st.blobs.extend(new_blobs);
    }
    for (id, i, h) in new_thermals {
        if let Some(e) = st.let_go.iter_mut().find(|e| e.0 == id) {
            e.1 = i;
        } else {
            st.let_go.push((id, i));
        }
        if st.thermals.len() < 900 {
            st.thermals.push(h);
        }
    }
}
