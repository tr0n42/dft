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
    /// What each pulse throws, let go over the first part of the pulse
    /// rather than all at once (by beam, when, what): its smoke blends
    /// into the last pulse's.
    pending: Vec<(u64, f64, Thermal)>,
    /// Blobs of molten rock flung out of the mouth.
    blobs: Vec<Blob>,
    /// Lightning in the plume.
    bolts: Vec<Bolt>,
}

/// A bolt of lightning in the plume, between two knots of its smoke or
/// from one down to the beam (cinematic critic's challenge, 9 Dec: ash
/// plumes make their own lightning). Jagged, in ION's palest steps, on the
/// world's grid; lit for a few frames, then a restrike.
#[derive(Clone, Copy)]
struct Bolt {
    /// Its beam.
    id: u64,
    a: (f64, f64),
    b: (f64, f64),
    born: f64,
    seed: u64,
}

/// How long a bolt lasts, with its restrike (s).
const BOLT_S: f64 = 0.22;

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
    /// Its beam.
    id: u64,
    /// A slab: a big dark tumbling lump of rock, not glowing (the others:
    /// hero streaks, and fine molten droplets): cinematic critic, round
    /// seven ("the same shape repeated reads as stamped").
    slab: bool,
    /// A hero chunk: big, fast, with a long trail of embers and smoke; the
    /// rest are small and darker (cinematic critic, round four: confetti).
    hero: bool,
}

/// How long a blob may fly (s).
const BLOB_S: f64 = 25.0;

/// A bubble of hot vapour and dust a pulse lets go at the mouth (critics,
/// 9 Dec: a plume that rises on its own, upright whatever the beam's
/// slant, and stays where it was let go as a sweep moves on).
#[derive(Clone, Copy)]
#[allow(dead_code)]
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
    /// (Unused since the plume is painted as one field; kept for the
    /// blobs' trails.)
    #[allow(dead_code)]
    /// The whole plume's reach (m), which sets the size of its blocks: the
    /// same for every thermal of a beam, so they share one grid (art
    /// critic, round two: a mosaic of grains).
    grain: f64,
}

static STATE: Mutex<State> = Mutex::new(State { shows: Vec::new(), now: Vec::new(), ended: Vec::new(), thermals: Vec::new(), let_go: Vec::new(), pending: Vec::new(), blobs: Vec::new(), bolts: Vec::new() });

/// How long its shaft glows after it ends, cooling (s).
const AFTERGLOW_S: f64 = 11.0;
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
                crate::fx::emit(mouth.0, mouth.1, 4.0 * w + 40.0, pal255(&crate::look::ION, 0.2), 1.0);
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
    st.bolts.retain(|b| now - b.born < BOLT_S);
}

/// What a spotter drone marks for each beam (units.rs `spotters`): from a
/// little before its precharge until it ends.
pub fn targets(now: f64) -> Vec<crate::units::SpotTarget> {
    let st = STATE.lock().unwrap();
    st.shows
        .iter()
        .map(|s| {
            let end = st.ended.iter().find(|e| e.0 == s.id).map_or(s.t_on + s.beam.dur_s, |e| e.1).max(now.min(s.t_on));
            // (Wider for a stronger beam, whose plume and spray reach further:
            // accuracy critic, 10 Dec.)
            let reach = ((150.0 + 12.0 * s.beam.width_m) * (s.beam.power_gw / 20_000.0).cbrt().clamp(0.6, 4.0)).min(1500.0);
            // (Its laser off half a second after the beam lands, handing over
            // to it, unless the beam sweeps: then it leads the beam along:
            // cinematic critic, 10 Dec.)
            let off = if s.beam.sweep_mps > 0.0 { end } else { (s.t_on + 0.5).min(end) };
            // (It hovers at 72 degrees over the spot, above the spray thrown
            // as steep as 70 degrees (ion.rs `pulse_out`) and outside the
            // cap of the rising plume (about 14 degrees off the beam): the
            // accuracy critic, round three; a knock every pulse.)
            crate::units::SpotTarget { id: s.id, ground: s.entry, heading: s.beam.heading, angle_deg: s.beam.angle_deg, t_from: s.t_on - crate::units::SPOT_LEAD_S, t_lase: s.t_on - 1.6, t_hit: s.t_on, t_laser_off: off, t_end: end, reach, elev_deg: 72.0, dist_m: (0.75 * reach).max(100.0 + 2.0 * s.beam.width_m), mark_m: 0.6 * reach, shock_m: 2.0, pulse_s: s.beam.period_s.max(0.2), air: s.air }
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
    let r_base = (6.0 * (e_pulse / 1e11).cbrt() * k_plume * wk.powf(0.5)).clamp(6.0, 260.0);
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
    // (Lots of it: 30-80 pieces a pulse, cinematic critic, round nine.)
    let nb = ((26.0 + 12.0 * wk.sqrt()) * bm * k_spray.sqrt()).min(90.0) as i64;
    let heroes = 1 + (rnd(39) * 2.0) as i64 + if burst { 3 } else { 0 };
    for k in 0..nb {
        let hero = k < heroes;
        let sg = if burst && rnd(41 + k) < 0.75 { lop } else if k % 2 == 0 { -1.0 } else { 1.0 };
        let a = (20.0 + 45.0 * rnd(40 + k)).to_radians();
        let sp = (40.0 + 70.0 * rnd(60 + k)) * k_spray * if hero { 1.4 } else { 0.8 };
        let vel = (up.0 * a.cos() * sp + along.0 * sg * a.sin() * sp, up.1 * a.cos() * sp + along.1 * sg * a.sin() * sp);
        let slab = !hero && rnd(85 + k) < 0.35;
        let n = if hero { 4 + (rnd(80 + k) * 2.0) as i32 + (wk / 4.0).min(3.0) as i32 } else if slab { 2 + (rnd(80 + k) * 5.0) as i32 + (wk / 6.0).min(3.0) as i32 } else { 1 };
        let vel = if slab { (vel.0 * 0.6, vel.1 * 0.6) } else if !hero { (vel.0 * 1.3, vel.1 * 1.3) } else { vel };
        bl.push(Blob { id: s.id, from: (entry.0 + up.0 * 2.0, entry.1 + up.1 * 2.0), vel, born: now + 0.15 * rnd(90 + k), n, seed: sd ^ (k as u64) << 8, trail: 0, r_trail: (0.12 * r0).max(3.0 * grid), grain, hero, slab });
    }
    th.push((s.id, i, Thermal { at: base, born: now, r: r0, seed: sd, side_v: (rnd(30) - 0.5) * vs + if burst { lop * vs } else { 0.0 }, buoy: 1.0 - 0.4 * broad, up_v: vs * rnd(31), life: THERMAL_S, grain }));
    // The beam's own jets: 3 to 5 directions it keeps, each drifting slowly,
    // so the plume stays split into distinct leaning bodies with sky
    // between them instead of averaging into one oval (cinematic critic,
    // round four); a burst throws one more, lopsided.
    let jr = |j: i64, k: i64| dft_sim::noise::unit(dft_sim::noise::hash(seed, j, k, 0x7E5));
    let n_jets = 3 + (jr(0, 0) * 3.0) as i64;
    let t = now - s.t_on;
    // Which side each jet goes this pulse: tossed afresh every pulse, the
    // toss biased one way for the whole beam (so it leans, never mirrors):
    // cinematic critic, round six ("a mirror-image butterfly").
    let bias = 0.25 + 0.5 * jr(0, 9);
    // Now and then a shove: one jet torn hard sideways.
    // (A shove most pulses: the plume knocked off balance each beat, no
    // two alike: cinematic critic, round fourteen.)
    let shove = rnd(210) < 0.6;
    let shoved = (rnd(211) * n_jets as f64) as i64;
    for j in 0..n_jets + if burst { 1 } else { 0 } {
        let sg = if j >= n_jets { lop } else if rnd(150 + j) < bias { 1.0 } else { -1.0 };
        // A narrow beam: a fast, tall, ragged jet; a wide one: a low,
        // rolling surge (cinematic critic, round six: width gave the same
        // thing bigger).
        let (a_lo, a_hi) = (8.0 + 40.0 * broad, 35.0 + 50.0 * broad);
        // (Even a narrow beam throws one jet low and wide each pulse, its
        // side tossed afresh: the base the widest, dirtiest part, not a
        // pinched spindle: cinematic critic, round ten.)
        let low = j == (rnd(160) * n_jets as f64) as i64;
        let (a_lo, a_hi) = if low { (55.0, 80.0) } else { (a_lo, a_hi) };
        let a0 = a_lo + (a_hi - a_lo) * if low { rnd(161) } else { jr(j, 1) };
        let a = (a0 + 12.0 * (t / (6.0 + 4.0 * jr(j, 2)) + 6.0 * jr(j, 3)).sin() + 14.0 * (rnd(100 + j) - 0.5)).clamp(5.0, 88.0).to_radians();
        let hard: f64 = if shove && j == shoved { 3.0 } else { 1.0 };
        let sp = vs * (1.8 + 1.5 * jr(j, 4)) * (0.7 + 0.6 * rnd(110 + j));
        let buoy = (0.2 + 0.6 * jr(j, 5)) * (1.0 - 0.6 * broad);
        let up_v = sp * a.cos() * (1.5 - 0.8 * broad);
        th.push((s.id, i, Thermal { at: base, born: now, r: r0 * (0.45 + 0.4 * jr(j, 6)) * (0.8 + 0.4 * rnd(120 + j)) * hard.sqrt(), seed: sd ^ (0x10B0 + j as u64), side_v: sg * sp * a.sin() * hard, buoy, up_v, life: (0.55 + 0.35 * jr(j, 7)) * THERMAL_S, grain }));
    }
    // A heavy share every pulse: thrown up and out, too laden with rock to
    // rise, slumping back over the mouth and rolling out along the ground,
    // unevenly either way.
    for k in 0..2 {
        let sg = if rnd(400 + k) < bias { 1.0 } else { -1.0 };
        let sp = vs * (1.2 + 1.0 * rnd(410 + k));
        th.push((s.id, i, Thermal { at: base, born: now, r: r0 * (0.5 + 0.3 * rnd(420 + k)), seed: sd ^ (0x3B0 + k as u64), side_v: sg * sp * 0.7, buoy: 0.03, up_v: sp, life: 0.5 * THERMAL_S, grain }));
    }
    // Runners along the ground: more of them, and every pulse, for a wide
    // beam's rolling surge.
    {
        let n_run = 2 + (3.0 * broad) as i64;
        for k in 0..n_run {
            let sg = if rnd(300 + k) < bias { 1.0 } else { -1.0 };
            let k = k + 3;
            let v = sg * vs * (2.6 + 1.0 * rnd(k)) * (1.0 + 0.6 * broad);
            let low = (entry.0 + up.0 * (0.35 * r0), entry.1 + up.1 * (0.35 * r0));
            th.push((s.id, i, Thermal { at: low, born: now, r: 0.5 * r0 * (1.0 + broad), seed: sd ^ (0x2B0 + k as u64), side_v: v, buoy: 0.12, up_v: 0.0, life: 0.5 * THERMAL_S, grain }));
        }
    }
}

/// A bolt's path: its main stroke, jagged (each segment's middle pushed
/// aside a little, five times over), and its fork (only into thick smoke).
/// The same path is drawn and lights the smoke (art critic, round nine).
fn bolt_path(b: &Bolt) -> (Vec<(f64, f64)>, Vec<(f64, f64)>) {
    let jag = |from: (f64, f64), to: (f64, f64), key: u64, rough: f64| -> Vec<(f64, f64)> {
        let mut pts = vec![from, to];
        for it in 0..5 {
            let mut next = Vec::with_capacity(pts.len() * 2);
            for (k, w2) in pts.windows(2).enumerate() {
                let (p0, p1) = (w2[0], w2[1]);
                let len = (p1.0 - p0.0).hypot(p1.1 - p0.1);
                let n = ((p0.1 - p1.1) / len.max(1e-6), (p1.0 - p0.0) / len.max(1e-6));
                let o = (dft_sim::noise::unit(dft_sim::noise::hash(key, it, k as i64, 0xB0B)) - 0.5) * len * rough;
                next.push(p0);
                next.push(((p0.0 + p1.0) * 0.5 + n.0 * o, (p0.1 + p1.1) * 0.5 + n.1 * o));
            }
            next.push(*pts.last().unwrap());
            pts = next;
        }
        pts
    };
    let main = jag(b.a, b.b, b.seed, 0.5);
    let fork_at = main[main.len() / 3 + (b.seed % 7) as usize];
    let len = (b.a.0 - b.b.0).hypot(b.a.1 - b.b.1);
    let fa = dft_sim::noise::unit(dft_sim::noise::hash(b.seed, 1, 2, 0xF0)) * std::f64::consts::TAU;
    let fork_end = (fork_at.0 + fa.cos() * 0.3 * len, fork_at.1 + fa.sin() * 0.3 * len);
    let fork = if crate::plume::density(b.id, fork_end) > 0.35 { jag(fork_at, fork_end, b.seed ^ 0xF0F, 0.6) } else { Vec::new() };
    (main, fork)
}

/// When a bolt is lit (its strike, dark a moment, its restrike), eased.
fn bolt_lit(age: f64) -> f64 {
    let a = crate::look::envelope(age, 0.07, 0.01, 0.02);
    let b = crate::look::envelope(age - 0.12, 0.08, 0.01, 0.03);
    a.max(b)
}

/// What `paint_beam` needs to know of a beam this frame.
struct BeamPaint<'a> {
    entry: (f64, f64),
    way: (f64, f64),
    d_top: f64,
    d_end: f64,
    w: f64,
    pre: bool,
    a_pre: f64,
    pulse: f64,
    air: bool,
    seed: u64,
    now: f64,
    /// How far it has gone out (0 on .. 1 off): its core steps down ION as
    /// it pinches off, never gone at full strength (art critic, round
    /// fourteen).
    off_k: f64,
    bucket: f64,
    smoky: &'a [bool],
}

/// The beam as one continuous column (Benjamin, 9 Dec: "the beam itself
/// be contiguous. Thicker beams look like blobs"): every block within its
/// width along its whole length, its edges straight and steady, stepping
/// down ION from its core out to its edge, a slow ripple flowing along it
/// (its pulse); white only at the face. Round it, in clear air only, its
/// sheath of ionised air, faint and dithered. Above where it enters never
/// over the ground; below, only in its open shaft.
fn paint_beam(v: &View, b: BeamPaint, gr: &Ground) {
    let m = crate::look::grid_m(v).max(1.0);
    let (l, bt, r, t) = v.bounds();
    let core_half = 0.5 * b.w * (0.85 + 0.15 * b.pulse);
    let sheath_half = if b.air && !b.pre { 0.8 * b.w } else { 0.0 };
    let half = core_half.max(sheath_half) + m;
    // The rows it crosses, and in each the span of x it covers.
    let (p0, p1) = ((b.entry.0 + b.way.0 * b.d_top, b.entry.1 + b.way.1 * b.d_top), (b.entry.0 + b.way.0 * b.d_end, b.entry.1 + b.way.1 * b.d_end));
    let (y0, y1) = ((p0.1.min(p1.1) - half).max(bt), (p0.1.max(p1.1) + half).min(t));
    if y1 <= y0 {
        return;
    }
    let (j0, j1) = ((y0 / m).floor() as i64, (y1 / m).ceil() as i64);
    let wy = b.way.1;
    let span = |j: i64| -> [(i64, i64); 2] {
        let y = (j as f64 + 0.5) * m;
        let (xa, xb) = if wy.abs() > 0.05 {
            let tt = (y - b.entry.1) / wy;
            let x = b.entry.0 + b.way.0 * tt;
            let e = half / wy.abs();
            (x - e, x + e)
        } else {
            (p0.0.min(p1.0) - half, p0.0.max(p1.0) + half)
        };
        let (xa, xb) = (xa.max(l), xb.min(r));
        if xb <= xa {
            return [(0, -1), (0, -1)];
        }
        [((xa / m).floor() as i64, (xb / m).ceil() as i64), (0, -1)]
    };
    let cell = |i: i64, j: i64| -> Option<[f32; 4]> {
        let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
        let (ex, ey) = (x - b.entry.0, y - b.entry.1);
        let d = ex * b.way.0 + ey * b.way.1;
        if d < b.d_top || d > b.d_end + 0.5 * m {
            return None;
        }
        let off = (ex * b.way.1 - ey * b.way.0).abs();
        if d > 0.0 {
            if !(gr.open)(x.floor() as i64, y.floor() as i64) {
                return None;
            }
        } else if (gr.under)(x, y) {
            return None;
        }
        let roll = dft_sim::noise::unit(dft_sim::noise::hash(b.seed, i, j, 0xBEA7)) - 0.5;
        if off <= core_half {
            // Its core: brightest in the middle, a step down to each edge,
            // in bands; a slow ripple flowing along it.
            let ripple = dft_sim::noise::value(b.seed ^ 0x9177, d / (3.0 * b.w.max(4.0)) - b.now * 3.0, 0.0) - 0.5;
            let rel = off / core_half.max(1e-6);
            let band = if rel < 0.35 { 0.0 } else if rel < 0.75 { 1.0 } else { 2.0 };
            if b.pre {
                let q = 0.55 + 0.1 * band;
                let c = crate::look::ION.at(q);
                return Some([c[0], c[1], c[2], crate::look::alpha_dither(b.a_pre as f32, roll)]);
            }
            let face = d > b.d_end - 1.5 * b.w && b.d_end > 0.0;
            // (White only at the face; its body from ION's second step (art
            // critic, round fourteen); a wide beam paler and softer, a
            // narrow one a needle (cinematic critic, round fourteen).)
            let soft = (0.16 * (b.w / 6.0).max(0.2).log10()).clamp(-0.03, 0.12);
            let q = if face { 0.05 + 0.12 * band + 0.2 * (1.0 - b.pulse) } else { 0.19 + soft + 0.12 * band + 0.12 * (1.0 - b.pulse) + 0.08 * ripple } + 0.4 * b.off_k;
            // (Its core solid and the brightest thing about it, a step over
            // any lit smoke: art critic, round thirteen, "one focus".)
            let a = (if face || band < 0.5 { 1.0 } else { 0.85 * (0.7 + 0.3 * b.pulse) * (1.0 - 0.15 * band) }) * (1.0 - b.off_k * b.off_k);
            let c = crate::look::ION.at(q.clamp(0.0, 0.95));
            return Some([c[0], c[1], c[2], crate::look::alpha_dither(a as f32, roll)]);
        }
        if off <= sheath_half && d < 0.0 {
            // Its sheath, in clear air only.
            let k = (((d - b.d_top) / b.bucket) as usize).min(b.smoky.len().saturating_sub(1));
            if b.smoky.get(k).copied().unwrap_or(false) {
                return None;
            }
            let fade = 1.0 - (off - core_half) / (sheath_half - core_half).max(1e-6);
            let a = (0.1 + 0.16 * b.pulse) * (0.4 + 0.6 * fade);
            let c = crate::look::ION.at(0.6 + 0.15 * (1.0 - fade));
            return Some([c[0], c[1], c[2], crate::look::alpha_dither(a as f32, roll)]);
        }
        None
    };
    crate::look::paint_rows(v, m, j0, j1, span, cell);
}

/// How strong a beam is this moment: each pulse eases up to full and back
/// to half (never off).
fn pulse_of(s: &IonShow, now: f64) -> f64 {
    let per = s.beam.period_s.max(0.05);
    let duty = s.beam.duty.clamp(0.05, 1.0);
    if duty >= 0.999 {
        1.0
    } else {
        // (A smooth wave, peaking mid-way through its on-time, its swell
        // and ebb blending one pulse into the next: Benjamin, 9 Dec,
        // "add blending to the pulses".)
        let ph = ((now - s.t_on).max(0.0) / per).fract();
        let x = ph - 0.5 * duty;
        let b = 0.5 + 0.5 * (std::f64::consts::TAU * x).cos();
        0.5 + 0.5 * b.powf(0.8 + 0.6 * (1.0 - duty))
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

/// Time spent per part of `draw` (DFT_PLUMEPROF; ns).
static IPROF: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];
fn iprof(i: usize, t: std::time::Instant) {
    IPROF[i].fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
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
    let tq = std::time::Instant::now();
    // The plume: a fluid round each beam's mouth (plume.rs), drawn first so
    // the beam shows over and through it.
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
            let fade = st.ended.iter().find(|e| e.0 == s.id).map_or(1.0, |e| crate::look::envelope(now - e.1, 0.2, 0.0, 0.2));
            if fade <= 0.0 {
                return None;
            }
            let (entry, way) = st.now.iter().find(|n| n.id == s.id).map_or((s.entry, s.way), |n| (n.entry, n.way));
            // (Each pulse swings it hard: lit, then dim: cinematic critic,
            // round six. At switch-off a last surge, then dying away.)
            let after = st.ended.iter().find(|e| e.0 == s.id).map(|e| now - e.1);
            // (No surge left after it: its light goes out with it, no ghost
            // column: art critic, round eight.)
            let surge = 1.0;
            let _ = after;
            let glow = (0.55 + 0.35 * (s.beam.width_m / 6.0).max(0.2).sqrt().min(3.0)) * (0.2 + 0.8 * pulse_of(s, now)) * fade * surge;
            Some((entry, way, s.beam.width_m * k_beam, glow))
        })
        .collect();
    let shafts: Vec<crate::look::Shaft> = beams.iter().map(|&(entry, way, bw, glow)| crate::look::Shaft { entry, way, w: bw, k: glow }).collect();
    // (Lightning lights the smoke round it too.)
    let mut flashes: Vec<crate::plume::Flash> = Vec::new();
    for b in &st.bolts {
        let age = now - b.born;
        let k = bolt_lit(age);
        if !(0.0..BOLT_S).contains(&age) || k <= 0.01 {
            continue;
        }
        let (main, fork) = bolt_path(b);
        for path in [&main, &fork] {
            for w2 in path.windows(2) {
                flashes.push((w2[0], w2[1], (1.4 * k) as f32));
            }
        }
    }
    let ids: Vec<u64> = st.shows.iter().map(|s| s.id).collect();
    crate::plume::draw(v, grid, now, gr.under, &shafts, &flashes, &ids);
    // The chunks flying through it, shoving it along their paths and tearing
    // holes in it (Benjamin, 9 Dec: "a lot of material would be caught up in
    // the smoke, disrupting it").
    let mut stirs: Vec<(u64, (f64, f64), (f64, f64), f64)> = Vec::new();
    {
        let g = crate::tune::screen("ion_blob_pull", 9.81);
        for bl in st.blobs.iter() {
            let age = now - bl.born;
            if !(0.05..10.0).contains(&age) {
                continue;
            }
            let u = up_of(bl.from);
            let p = (bl.from.0 + bl.vel.0 * age - u.0 * 0.5 * g * age * age, bl.from.1 + bl.vel.1 * age - u.1 * 0.5 * g * age * age);
            let vel = (bl.vel.0 - u.0 * g * age, bl.vel.1 - u.1 * g * age);
            stirs.push((bl.id, p, vel, (if bl.hero { 7.0 } else if bl.slab { 4.0 } else { 1.5 }) * bl.n as f64 * grid.max(1.0)));
        }
    }
    iprof(0, tq);
    let tq = std::time::Instant::now();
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
        // (Close together and overlapping, so the trail is one streak in
        // the plume's field, not a dotted line: art critic, round four.)
        let due = (age / 0.12) as u32;
        if b.hero && due > b.trail && age < 10.0 {
            crate::fx::spark(p.0, p.1, 2, pal255(&crate::look::FIRE, 0.25), 6.0);
            trails.push((bi, due, Thermal { at: p, born: now, r: b.r_trail, seed: b.seed ^ ((due as u64) << 12), side_v: 0.0, buoy: 0.15, up_v: 0.0, life: 6.0, grain: b.grain }));
        }
        if !seen(p, 10.0) {
            continue;
        }
        let q = (age / 6.0).min(1.0);
        let side = (-up.1, up.0);
        for du in 0..b.n {
            for dw in 0..b.n {
                // (Each its own ragged shape: blocks off its edge dropped by
                // its own dice, not the same cross every time: art critic,
                // round eight.)
                // (A ragged outline: each block kept if it lies within a
                // radius that wanders round the chunk by its own dice.)
                let (cu, cw) = (du as f64 - 0.5 * (b.n - 1) as f64, dw as f64 - 0.5 * (b.n - 1) as f64);
                let ang = cw.atan2(cu);
                let rad = 0.5 * b.n as f64 * (0.65 + 0.5 * dft_sim::noise::value(b.seed ^ 0xB10C, ang.cos() * 1.3 + 2.0, ang.sin() * 1.3 + 2.0));
                if b.n >= 3 && cu.hypot(cw) > rad {
                    continue;
                }
                let (ou, ow) = ((du as f64 - 0.5 * b.n as f64 + 0.5) * gm, (dw as f64 - 0.5 * b.n as f64 + 0.5) * gm);
                let c = (p.0 + side.0 * ou + up.0 * ow, p.1 + side.1 * ou + up.1 * ow);
                let jit = dft_sim::noise::unit(dft_sim::noise::hash(b.seed, du as i64, dw as i64, 0xB10B)) - 0.5;
                // (Slabs: broken rock, in the rock dust's darkest steps.)
                let col = if b.slab { crate::look::DUST.at(0.6 + 0.35 * (jit + 0.5)) } else { crate::look::FIRE.at(if b.hero { 0.15 + 0.45 * q } else { 0.25 + 0.5 * q } + 0.15 * jit) };
                crate::paint::cell_block_over(v, c.0, c.1, gm, [col[0], col[1], col[2], 1.0]);
            }
        }
        if b.hero && q < 0.8 {
            crate::fx::emit(p.0, p.1, 6.0 * b.n as f64 * gm, pal255(&crate::look::FIRE, 0.35), (0.4 * (1.0 - q)) as f32);
        }
    }
    let mut new_blobs = Vec::new();
    let mut new_thermals = Vec::new();
    let mut new_bolts: Vec<Bolt> = Vec::new();
    iprof(1, tq);
    let tq = std::time::Instant::now();
    for s in &st.shows {
        let cur = st.now.iter().find(|n| n.id == s.id).copied();
        let ended = st.ended.iter().find(|e| e.0 == s.id).map(|e| e.1);
        let (entry, way, front, energy) = cur.map_or((s.entry, s.way, 0.0, 0.0), |n| (n.entry, n.way, n.front, n.energy_j));
        let up = up_of(entry);
        let seed = s.id;
        let w = (s.beam.width_m * k_beam).max(3.0 * grid);
        let _ = grid;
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
            // (Where along it the smoke is, every two widths, for its sheath:
            // the sheath only in clear air.)
            let side = (-way.1, way.0);
            let bucket = (2.0 * w).max(8.0);
            let nb = (((d_end.min(0.0) - d_top) / bucket).ceil().max(0.0) as usize).min(4000);
            let smoky: Vec<bool> = (0..=nb)
                .map(|k| {
                    let d = d_top + k as f64 * bucket;
                    let p = at(d);
                    seen(p, 4.0 * w) && [-1.5, 0.0, 1.5].iter().any(|&o| crate::plume::density(s.id, (p.0 + side.0 * o * w, p.1 + side.1 * o * w)) > 0.1)
                })
                .collect();
            paint_beam(v, BeamPaint {
                entry,
                way,
                d_top,
                d_end,
                w,
                pre,
                a_pre,
                pulse,
                air: s.air,
                seed,
                now,
                off_k: ended.map_or(0.0, |te| ((now - te) / PINCH_S).clamp(0.0, 1.0)),
                bucket,
                smoky: &smoky,
            }, gr);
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
                    // Lightning in the plume, between its knots or down to
                    // the beam.
                    let k_arcs = crate::tune::spectacle(dft_sim::spectacle::Part::IonArcs);
                    let rb = |k: i64| dft_sim::noise::unit(dft_sim::noise::hash(seed, i as i64, k, 0xB017));
                    // (Knots of the plume near the beam: points tried round
                    // it, kept where the smoke is thick.)
                    let mut near: Vec<((f64, f64), f64)> = Vec::new();
                    for k in 0..40 {
                        let d = 30.0 + 600.0 * rb(200 + k);
                        let o = (rb(300 + k) - 0.5) * 2.0 * (200.0 + 4.0 * w);
                        let q = (entry.0 - way.0 * d - way.1 * o, entry.1 - way.1 * d + way.0 * o);
                        if crate::plume::density(s.id, q) > 0.35 {
                            near.push((q, 25.0));
                        }
                    }
                    // (Fewer and bigger: one long bolt every few pulses is a
                    // beat, many small ones noise: cinematic critic.)
                    let n_bolts = if rb(0) < 0.4 * k_arcs { 1 } else { 0 };
                    if !near.is_empty() {
                        for k in 0..n_bolts {
                            let (c1, r1) = near[(rb(10 + k) * near.len() as f64) as usize % near.len()];
                            let a = (c1.0 + (rb(20 + k) - 0.5) * r1, c1.1 + (rb(30 + k) - 0.5) * r1);
                            // (Between knots of smoke, out where they show,
                            // not onto the beam: art critic, round six.)
                            // (Now and then down to the ground beside the
                            // mouth instead: disorder against the beam's
                            // order: cinematic critic, round ten.)
                            let b = if rb(90 + k) < 0.35 {
                                let side = (-way.1, way.0);
                                let o = (if rb(91 + k) < 0.5 { -1.0 } else { 1.0 }) * (60.0 + 150.0 * rb(92 + k));
                                (entry.0 + side.0 * o + up.0 * 2.0, entry.1 + side.1 * o + up.1 * 2.0)
                            } else if near.len() > 1 {
                                let (c2, r2) = near[(rb(50 + k) * near.len() as f64) as usize % near.len()];
                                (c2.0 + (rb(60 + k) - 0.5) * r2, c2.1 + (rb(70 + k) - 0.5) * r2)
                            } else {
                                let al = (a.0 - entry.0) * way.0 + (a.1 - entry.1) * way.1;
                                (entry.0 + way.0 * al, entry.1 + way.1 * al)
                            };
                            if (a.0 - b.0).hypot(a.1 - b.1) > 120.0 {
                                new_bolts.push(Bolt { id: s.id, a, b, born: now + 0.25 * rb(80 + k), seed: seed ^ ((i as u64) << 16) ^ k as u64 });
                            }
                        }
                    }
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
                pulse_out(s, 99_999, now, entry, up, w, grid, k_plume, 2.5, &mut new_thermals, &mut new_blobs);
                // The plume's charge dumping to the ground either side as the
                // beam cuts out (cinematic critic, round eleven).
                let k_arcs = crate::tune::spectacle(dft_sim::spectacle::Part::IonArcs);
                let side = (-way.1, way.0);
                let n = (1.0 + 3.0 * k_arcs).round() as i64;
                for k in 0..n {
                    let r = |q: i64| dft_sim::noise::unit(dft_sim::noise::hash(seed, k, q, 0xD15C));
                    let d = 60.0 + 300.0 * r(1);
                    let a = (entry.0 - way.0 * d + side.0 * (r(2) - 0.5) * 120.0, entry.1 - way.1 * d + side.1 * (r(2) - 0.5) * 120.0);
                    let o = (if r(3) < 0.5 { -1.0 } else { 1.0 }) * (40.0 + 160.0 * r(4));
                    let b = (entry.0 + side.0 * o + up.0 * 2.0, entry.1 + side.1 * o + up.1 * 2.0);
                    new_bolts.push(Bolt { id: s.id, a, b, born: now + 0.45 * r(5), seed: seed ^ 0xD15C ^ k as u64 });
                }
            }
            // a last bright pulse down the beam's line as it pinches off,
            if after < 0.5 {
                // (Eased in and out, a beam's width or two: no fatter
                // second beam popping on: art critic, round eleven.)
                let k = crate::look::envelope(after, 0.5, 0.08, 0.3);
                let mut d = 0.0;
                while d < 1500.0 {
                    let p = (entry.0 - way.0 * d, entry.1 - way.1 * d);
                    if seen(p, 8.0 * w + 80.0) {
                        crate::fx::emit(p.0, p.1, 2.0 * w + 30.0, pal255(&crate::look::ION, 0.2), (1.3 * k) as f32);
                    }
                    d += 4.0 * w + 40.0;
                }
            }
            // a last flare at the face,
            if after < 0.5 {
                let f = at(front);
                crate::fx::emit(f.0, f.1, 8.0 * w + 60.0, pal255(&crate::look::FIRE, 0.05), (3.0 * (1.0 - after / 0.5)) as f32);
            }
            // its glass lining itself glowing white, then orange, then dark,
            // down all its depth (cinematic critic, round four: light in an
            // empty shaft lit nothing): the real cells beside its shaft, the
            // rock it glazed, glowing as molten ground does (art critic,
            // round five: not lines drawn beside it).
            if after < AFTERGLOW_S {
                let q = after / AFTERGLOW_S;
                let m = grid.max(1.0);
                let side = (-way.1, way.0);
                let rr = 0.5 * s.beam.width_m + 0.5;
                let c = pal255(&crate::look::FIRE, 0.05 + 0.7 * q);
                let mut d = 0.0;
                while d < front {
                    let p = at(d);
                    if seen(p, rr + 2.0 * m) {
                        for sg in [-1.0, 1.0] {
                            // (The first rock out from its axis: its glazed
                            // wall, wherever the shaft's edge really is.)
                            let mut o = 0.5 * s.beam.width_m;
                            while o < rr + 40.0 && (gr.open)((p.0 + side.0 * sg * o).floor() as i64, (p.1 + side.1 * sg * o).floor() as i64) {
                                o += 1.0;
                            }
                            // (Three cells deep, so it shows at the usual
                            // zoom: cinematic critic, round eleven.)
                            for dd in 0..3 {
                                let oo = o + dd as f64;
                                let x = (p.0 + side.0 * sg * oo, p.1 + side.1 * sg * oo);
                                if !(gr.open)(x.0.floor() as i64, x.1.floor() as i64) {
                                    crate::fx::glow(x.0.floor(), x.1.floor(), 1.0, 1.0, c, (2.0 * (1.0 - q) * (1.0 - q) * (1.0 - 0.25 * dd as f64)) as f32);
                                }
                            }
                        }
                    }
                    d += 1.0;
                }
            }
            // and the light of it, too.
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
    iprof(2, tq);
    let tq = std::time::Instant::now();
    // The lightning: a jagged path (each segment's middle pushed aside a
    // little, five times over), with a fork, in ION's palest steps on the
    // world's grid; lit, dark a moment, then a restrike, then gone.
    if st.bolts.len() < 64 {
        st.bolts.extend(new_bolts);
    }
    for b in &st.bolts {
        let age = now - b.born;
        let lit = (0.0..0.07).contains(&age) || (0.12..0.2).contains(&age);
        // (Its light fades in and out over its whole life, a few frames,
        // never one: art critic, round five.)
        let env = crate::look::envelope(age, BOLT_S, 0.04, 0.12);
        let mid0 = ((b.a.0 + b.b.0) * 0.5, (b.a.1 + b.b.1) * 0.5);
        crate::fx::emit(mid0.0, mid0.1, 18.0, pal255(&crate::look::ION, 0.2), (1.0 * env) as f32);
        if !lit || !seen(((b.a.0 + b.b.0) * 0.5, (b.a.1 + b.b.1) * 0.5), (b.a.0 - b.b.0).hypot(b.a.1 - b.b.1)) {
            continue;
        }
        let m = grid.max(1.0);
        let (main, fork) = bolt_path(b);

        // Two blocks wide (as wide as the beam beside it): a core in ION's
        // second step, its edge a step down, dithered.
        let c0 = crate::look::ION.at(0.2);
        let c1 = crate::look::ION.at(0.4);
        for (pi, path) in [&main, &fork].iter().enumerate() {
            for w2 in path.windows(2) {
                let (p0, p1) = (w2[0], w2[1]);
                let sl = (p1.0 - p0.0).hypot(p1.1 - p0.1).max(1e-6);
                let nrm = ((p0.1 - p1.1) / sl, (p1.0 - p0.0) / sl);
                let n = (sl / m).ceil().max(1.0) as i64;
                for k in 0..=n {
                    let f = k as f64 / n as f64;
                    let q = (p0.0 + (p1.0 - p0.0) * f, p0.1 + (p1.1 - p0.1) * f);
                    let core = if pi == 0 { c0 } else { c1 };
                    crate::paint::cell_block_over(v, q.0, q.1, m, [core[0], core[1], core[2], 1.0]);
                    let e = (q.0 + nrm.0 * m, q.1 + nrm.1 * m);
                    let a = crate::look::alpha_dither(0.75, dft_sim::noise::unit(dft_sim::noise::hash(b.seed, k, pi as i64, 0xED6)) - 0.5);
                    crate::paint::cell_block_over(v, e.0, e.1, m, [c1[0], c1[1], c1[2], a]);
                }
            }
        }
    }
    let mut sources: Vec<(u64, crate::plume::Source)> = Vec::new();
    let to_source = |h: &Thermal, dust: f32| -> crate::plume::Source {
        let u = up_of(h.at);
        let along = (-u.1, u.0);
        // (The heavy, rock-choked share, little buoyancy, carries more dust
        // and hardly any heat: it slumps back and rolls out along the
        // ground; the light share rises: cinematic critic's challenge,
        // round seven.)
        let heavy = (0.35 - h.buoy).max(0.0) as f32;
        crate::plume::Source { at: h.at, vel: (u.0 * h.up_v + along.0 * h.side_v, u.1 * h.up_v + along.1 * h.side_v), r: (3.0 * h.r).max(3.0 * grid.max(1.0)), dust: dust * (1.0 + 4.0 * heavy), heat: (1.4 * h.buoy.powf(1.6)) as f32, knot: true, load: (0.75 - 1.1 * h.buoy).clamp(0.05, 0.9) as f32, tint: 0.0 }
    };
    for (bi, due, h) in trails {
        st.blobs[bi].trail = due;
        // (A thin, faint streak: a hero chunk's wake, not a tube.)
        sources.push((st.blobs[bi].id, crate::plume::Source { r: 1.5 * grid.max(1.0), heat: 0.1, knot: false, ..to_source(&h, 0.12) }));
    }
    for i in landed.into_iter().rev() {
        st.blobs.swap_remove(i);
    }
    if st.blobs.len() < 600 {
        st.blobs.extend(new_blobs);
    }
    for (n, (id, i, h)) in new_thermals.into_iter().enumerate() {
        if let Some(e) = st.let_go.iter_mut().find(|e| e.0 == id) {
            e.1 = i;
        } else {
            st.let_go.push((id, i));
        }
        // (Spread over the first half of the pulse.)
        let per = st.shows.iter().find(|s| s.id == id).map_or(0.8, |s| s.beam.period_s.max(0.2));
        let lag = 0.5 * per * dft_sim::noise::unit(dft_sim::noise::hash(id, i as i64, n as i64, 0x8B1E));
        if st.pending.len() < 2000 {
            st.pending.push((id, now + lag, h));
        }
    }
    let due: Vec<(u64, f64, Thermal)> = st.pending.iter().filter(|p| p.1 <= now).copied().collect();
    st.pending.retain(|p| p.1 > now);
    for (id, _, h) in due {
        let h = Thermal { born: now, ..h };
        sources.push((id, to_source(&h, 24.0)));
    }
    iprof(3, tq);
    let tq = std::time::Instant::now();
    // Each beam's plume fed and stepped to now.
    for s in &st.shows {
        if now < s.t_on {
            continue;
        }
        let entry = st.now.iter().find(|n| n.id == s.id).map_or(s.entry, |n| n.entry);
        let e_pulse = s.beam.power_gw * 1e9 * s.beam.period_s.max(0.2) * s.beam.duty.clamp(0.05, 1.0);
        let r0 = (6.0 * (e_pulse / 1e11).cbrt() * k_plume * (s.beam.width_m / 6.0).max(0.2).powf(0.5)).clamp(6.0, 260.0);
        let reach = (plume_grain(r0) * 1.4).clamp(500.0, 3500.0);
        let src: Vec<crate::plume::Source> = sources.iter().filter(|x| x.0 == s.id).map(|x| x.1).collect();
        let st_: Vec<((f64, f64), (f64, f64), f64)> = stirs.iter().filter(|x| x.0 == s.id).map(|x| (x.1, x.2, x.3)).collect();
        // (After it ends, its dust settles out: heavier and heavier, its
        // underside sagging into curtains: cinematic critic, round seven.)
        let settle = st.ended.iter().find(|e| e.0 == s.id).map_or(1.0, |e| 1.0 + 5.0 * ((now - e.1) / 5.0).clamp(0.0, 1.0)) as f32;
        // (Its channel while it fires.)
        let channel = if st.ended.iter().all(|e| e.0 != s.id) { Some((entry, st.now.iter().find(|n| n.id == s.id).map_or(s.way, |n| n.way), s.beam.width_m * k_beam, 0.5 + 0.5 * pulse_of(s, now))) } else { None };
        crate::plume::feed(s.id, entry, reach, now, &src, &st_, settle, channel, gr.open);
        // (Once the beam is off and its stem done, it breaks up into the air
        // over the rest of its time, torn into wisps, until nothing is left
        // to see: cut off at AFTER_S, it was a still haze that vanished;
        // Benjamin, 10 Dec.)
        if let Some(e) = st.ended.iter().find(|e| e.0 == s.id) {
            // (Its eddies its column's width and smaller, to tear it into forks
            // and rags: a quarter of its reach, wider than the column, swayed
            // it whole (art and cinematic critics, break-up round).)
            crate::plume::disperse(s.id, e.1 + STEM_S, AFTER_S - STEM_S, 0.12 * reach);
        }
    }
    iprof(4, tq);
    if std::env::var("DFT_PLUMEPROF").is_ok() && { static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 60 == 59 } {
        let v: Vec<f64> = IPROF.iter().map(|a| a.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e6).collect();
        eprintln!("ionprof plume+stirs {:.1} blobs {:.1} beams {:.1} bolts+new {:.1} feed {:.1} ms (per 60 frames)", v[0], v[1], v[2], v[3], v[4]);
    }
}
