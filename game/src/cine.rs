//! The shared, modular part of how a blast is shown (docs/explosion-
//! sequence.md, "Cinematic beats"): each kind of charge is a recipe, a list
//! of beats each at its own time on the blast's timeline, built from the
//! same few painters, so a new kind of charge picks what it needs rather
//! than drawing everything anew. Everything here is drawn by the game's
//! clock from the moment the charge went off (`Boom::t`), worked out afresh
//! every frame from the blast's numbers and its roll of the dice, so it is
//! the same at any game speed and never piles up.
//!
//! The beats (each from what really happens; see the research in the doc):
//! - `Skirt`: dust thrown up off the ground racing out along it either way
//!   from a place, as a shock or a pressure wave runs out under or over the
//!   ground (a buried shot's spall reaching the surface; the air blast's
//!   dust wall).
//! - `Jets`: dust and gas jetting up out of cracks across a stretch of
//!   ground (the dome over a buried shot cracking before it bursts; hot gas
//!   at the burst).
//! - `Cavity`: a buried shot's hot gas filling every open cell it makes:
//!   the room round the charge, the gaps in its broken rock, the room under
//!   its rising dome (which rises as a blister on it), its crater; painted
//!   behind the ground, so always in the ground's own shape.
//! - `Mushroom`: what a fireball leaves as it cools: its cap of smoke and
//!   dust rising on, slowing, spreading and thinning over half a minute or
//!   more, on a stem of dust drawn up off the ground under it where the
//!   fireball touched it (a conventional charge's smoke black).
//!   (Until 30 Nov a fireball just cooled and was gone.)
//! - `Wilson`: the condensation shell, a white cloud in the air just behind
//!   the air blast's front that flashes into being and is gone within a
//!   second or so (Crossroads Able, Beirut 2020).
//! - `Shake`: the screen shaking, dying away (as a share of the blast's
//!   strength felt at the screen).
use crate::paint::{Col, Ground, Pos};
use crate::view::View;
use dft_sim::charge::Charge;
use dft_sim::swarm::Boom;

/// Each buried blast's open cells in its gas's reach, by its roll of the
/// dice: worked out once a tick for the blocks then on screen (see
/// `BeatKind::Cavity`).
static GAS_OPEN: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<u64, ([i64; 6], std::sync::Arc<Vec<(i64, i64)>>)>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(std::collections::HashMap::new()));

/// A beat of a blast's showing: when it starts (game s after the charge
/// went off) and what it is.
#[derive(Clone, Copy, Debug)]
pub struct Beat {
    pub at: f64,
    pub kind: BeatKind,
}

#[derive(Clone, Copy, Debug)]
pub enum BeatKind {
    /// From the ground over `x0` (m along it from the blast), out to
    /// `reach` m either way at `speed` m/s, thrown up to `high` m, lasting
    /// `life` s where it passes; `tint` 0 for rock dust, 1 for hot.
    Skirt { x0: f64, reach: f64, speed: f64, high: f64, life: f64, tint: f32 },
    /// Across `half` m either side of over the blast, `n` jets rising to
    /// `high` m over `dur` s; `hot` how much glowing gas there is in them.
    Jets { half: f64, n: u32, high: f64, dur: f64, hot: f32 },
    /// A buried blast's gas `depth` m down, in every open cell it reaches
    /// (its crater `half` m either side): under the dome, its top rising at
    /// `rise` m/s, for `dur` s, then bursting out of the crater; `hot` how
    /// much it glows (a nuclear charge's plasma).
    Cavity { half: f64, depth: f64, rise: f64, dur: f64, hot: f32 },
    /// From the fireball (`r` m across, rising at `v` m/s, from `h0` m over
    /// the blast), for `life` s; `stem` whether
    /// dust is drawn up under it, `smoke` how dark (0 a nuclear cloud's
    /// grey-brown, 1 an explosive's black smoke). (A stem only where the
    /// fireball touched the ground.)
    Mushroom { r: f64, from: f64, top: f64, life: f64, stem: bool, smoke: f64 },
    /// Round the blast in the air, at the air blast's front (leaving at
    /// `speed` m/s from `r0` m), for `life` s, `thick` m deep.
    Wilson { front: dft_sim::swarm::AirFront, lead: f64, life: f64, thick: f64 },
    /// The screen shaking `px` pixels, dying away over `dur` s.
    Shake { px: f32, dur: f64 },
    /// A secondary burst (the lever's `bursts`): a small fireball `r` m
    /// across, `dx` m along the ground and `dz` m up from the blast, for
    /// `life` s.
    Burst { dx: f64, dz: f64, r: f64, life: f64 },
}

/// How strong a blast is felt (its yield in kt from its size).
fn kt_of(bm: &Boom) -> f64 {
    (bm.size_m as f64 / 2.2 / 14.0).powi(3).max(1e-3)
}

/// A blast's recipe: its beats, from its kind and numbers.
pub fn recipe(bm: &Boom) -> Vec<Beat> {
    let kt = kt_of(bm);
    let cb = kt.cbrt();
    // How hard the screen shakes for this size (pixels).
    let sk = crate::tune::spectacle(dft_sim::spectacle::Part::Shake) as f32;
    let shake = |k: f32| ((3.0 + 5.0 * (kt * 10.0 + 1.0).log10()) as f32 * k).min(26.0) * sk;
    let mut v = Vec::new();
    if bm.fissure_m > 0.0 {
        // A fissure charge draws its own (fissure.rs): it runs along its
        // cracks, not from a middle.
        return v;
    }
    if bm.buried {
        let ts = bm.t_surface.max(0.0) as f64;
        let tv = (bm.t_vent as f64).max(ts + 0.05);
        let spall = (bm.spall_m as f64).max(bm.size_m as f64 * 0.8);
        // The shock reaching the ground: it jumps, dust thrown up over the
        // spall zone at once (the shock runs along under the ground far
        // faster than anything can be seen), a thump.
        v.push(Beat { at: ts, kind: BeatKind::Skirt { x0: 0.0, reach: spall, speed: spall / 0.12, high: 4.0 + 6.0 * cb, life: 1.2 + 0.4 * cb, tint: 0.0 } });
        v.push(Beat { at: ts, kind: BeatKind::Shake { px: shake(if bm.nuclear { 0.9 } else { 0.7 }), dur: 0.5 + 0.15 * cb } });
        // Its gas, in every open cell it reaches, from the moment it goes
        // off: round the charge, under the dome as it rises, in the crater
        // once it bursts (`dur` to then: none for a charge that never
        // bursts out, its gas cooling where it is).
        {
            let hot = if bm.nuclear || bm.charge == Charge::Antimatter { 1.0 } else { 0.0 };
            let dur = if bm.dome_mps > 0.0 && tv > ts + 0.05 { tv } else { 0.0 };
            v.push(Beat { at: 0.0, kind: BeatKind::Cavity { half: (bm.hole_m[0] as f64).max(4.0), depth: bm.depth_m as f64, rise: bm.dome_mps as f64, dur, hot } });
        }
        // The dome cracking: dust jets from its cracks, more and higher as
        // it rises, the last of them hot as the gas reaches them.
        // (From the dome's own cracks: over it, not the whole of the ground
        // kicked up round it, which past 100 Mt reaches several times
        // further: a 1 Gt blast's jets stood for a minute as a row of
        // pillars over untouched ground kilometres from its dome; 1 Dec.)
        let cracks = if bm.dome_mps > 0.0 && bm.hole_m[0] > 0.0 { (spall * 0.55).min(1.1 * bm.hole_m[0] as f64) } else { spall * 0.55 };
        if tv > ts + 0.2 {
            // (As many to the metre as over the whole: crowded onto the dome,
            // a 10 Mt one's hid it behind a curtain of dust.)
            let n = ((8.0 + 6.0 * cb.min(20.0)) * cracks / (spall * 0.55).max(1.0)).max(4.0);
            v.push(Beat { at: ts + 0.35 * (tv - ts), kind: BeatKind::Jets { half: cracks, n: n as u32, high: 6.0 + 9.0 * cb, dur: 0.65 * (tv - ts), hot: 0.0 } });
            // The burst: hot gas and glowing rock out of its middle, a
            // second thump.
            // (Mostly the ground's dust, glowing only near its foot for a
            // nuclear charge: a row of white-hot columns read as flames.)
            v.push(Beat { at: tv, kind: BeatKind::Jets { half: spall * 0.3, n: (5.0 + 2.5 * cb.min(20.0)) as u32, high: 12.0 + 16.0 * cb, dur: 0.6 + 0.2 * cb, hot: if bm.nuclear || bm.charge == Charge::Antimatter { 0.35 } else { 0.0 } } });
            v.push(Beat { at: tv, kind: BeatKind::Shake { px: shake(0.6), dur: 0.4 + 0.1 * cb } });
        }
        return v;
    }
    // In the open.
    // (As big as the fireball drawn, the lever's `fireball_size` in it: at
    // the lever's movie end a cap of the real fireball's size took over
    // from one over twice as big, its pieces left hanging round it; 8 Dec.)
    let ball = bm.fireball_m as f64 * crate::tune::spectacle(dft_sim::spectacle::Part::FireballSize);
    v.push(Beat { at: 0.0, kind: BeatKind::Shake { px: shake(if bm.nuclear || bm.charge == Charge::Antimatter { 1.0 } else { 0.8 }), dur: 0.6 + 0.2 * cb } });
    // Secondary bursts, a movie's (the lever's `bursts`: none up to today's
    // look, up to five at its end): smaller fireballs going off round the
    // first as it fades, staggered, as fuel and debris go off. A
    // conventional charge's only.
    if ball > 0.0 && bm.charge == Charge::Conventional {
        let pos = dft_sim::spectacle::position(crate::tune::screen, dft_sim::spectacle::Part::Bursts);
        let n = (5.0 * ((pos - dft_sim::spectacle::TODAY) / (1.0 - dft_sim::spectacle::TODAY)).clamp(0.0, 1.0)).round() as u64;
        let tf = (bm.fireball_s as f64).max(0.05);
        let u = |k: u64| crate::rnd::unit(bm.seed ^ 0xB0_57, k);
        for i in 0..n {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let at = tf * (0.5 + 0.45 * i as f64 + 0.3 * u(i * 4));
            let r = ball * (0.3 + 0.25 * u(i * 4 + 1));
            let dx = side * ball * (0.6 + 0.9 * u(i * 4 + 2));
            let dz = ball * (0.2 + 0.9 * u(i * 4 + 3));
            v.push(Beat { at, kind: BeatKind::Burst { dx, dz, r, life: 2.5 * tf + 0.4 } });
            v.push(Beat { at, kind: BeatKind::Shake { px: shake(0.25), dur: 0.3 } });
        }
    }
    // What the fireball leaves (on a body with air, which is when there is
    // a fireball): its cloud, taking over as it cools, rising on.
    if ball > 0.0 && bm.charge != Charge::Antimatter {
        let life = crate::drones::fireball_life(bm);
        let tf = (bm.fireball_s as f64).max(0.01);
        // (Rising on as the fireball did: `thermal_rise`, from when it
        // formed.)
        let from = 0.6 * life;
        // (A kinetic strike's cloud is rock dust, not an explosive's black
        // smoke: between the two.)
        // (It climbs for minutes, slowing, toward its top (`thermal_rise`)
        // and hangs there: a nuclear one's some 4 km up at 10 kt. Until 7
        // Dec it rose a few hundred metres and was gone in under a minute;
        // Benjamin's review.)
        let sl = crate::tune::spectacle(dft_sim::spectacle::Part::SmokeLife);
        let (mlife, smoke) = if bm.nuclear { (120.0 + 20.0 * cb.min(30.0), 0.0) } else if bm.charge == Charge::Kinetic { (60.0 + 10.0 * cb.min(20.0), 0.35) } else { (45.0 + 8.0 * cb.min(20.0), 1.0) };
        // (No higher than a few times the body's air: it spreads out at the
        // top of its sky. Our bodies' skies are thin, a few hundred metres
        // over a small world; climbing on to the real height, a 100 kt
        // cloud stood 7 km up in black space.)
        // (Its own top, by its buoyancy, comes from `thermal_rise`, not the
        // drawn sky: past the sky it rises on and fades out into space.
        // Benjamin, 9 Dec: "fade out over time as it floats into space. The
        // spectacle of orbit is the swarm". `top` is where it is gone by.)
        let top = SPACE_FADE * crate::look::atmosphere().max(ball);
        let mlife = mlife * sl;
        v.push(Beat { at: from, kind: BeatKind::Mushroom { r: ball * (1.2 + 0.8 * smoke), from: from - tf, top, life: mlife, stem: nuclear_stem(bm, ball), smoke } });
    }
    if bm.air_m > 0.0 && ball > 0.0 && bm.charge != Charge::Antimatter {
        // The condensation shell: just behind the air blast's front once it
        // has left the fireball, there for about a second, a whole sphere
        // round where it went off, cut off by the ground; on the
        // simulation's own front (the speed of sound from when it went
        // off), so where it meets the ground is where the ground is torn
        // up and the wave of it sets off (drones.rs). Over a burst in the
        // air, there until it has reached the ground. (It was a half circle
        // from the height it went off, an air burst's never reaching the
        // ground: Benjamin, 3 Dec.)
        // (On the simulation's front, faster than sound close in: until 9
        // Dec at 340 m/s, some 300 m short of where it was at 0.8 s.)
        let front = bm.air_front;
        let lead = front.secs(ball * 1.05);
        let from = (bm.air_t as f64).max(0.0) + lead;
        let high = (-(bm.depth_m as f64)).max(0.0);
        // (Still strong as it meets the ground: fading over its last
        // half, gone about as long again after.)
        let life = (0.7 + 0.25 * cb.min(20.0)).max(1.8 * (front.secs(high.max(ball * 1.05)) - lead) + 1.0);
        let cd = crate::tune::spectacle(dft_sim::spectacle::Part::Condensation);
        v.push(Beat { at: from, kind: BeatKind::Wilson { front, lead, life: life * cd, thick: (ball * 0.18).max(3.0) * cd } });
    }
    v
}

/// How long after it went off a blast's last beat is done (s): it is kept
/// on screen that long.
pub fn life(bm: &Boom) -> f64 {
    recipe(bm)
        .iter()
        .map(|b| {
            b.at + match b.kind {
                BeatKind::Skirt { reach, speed, life, .. } => reach / speed.max(1e-6) + life,
                BeatKind::Jets { dur, .. } => dur + 1.2,
                BeatKind::Cavity { dur, half, .. } => dur + crater_fill_s(half),
                // (The fluid cloud is kept 15 s more, thinning out: cut off
                // here, the whole blast stopped being drawn at its life and
                // the cloud popped out; art critic, 10 Dec.)
                BeatKind::Mushroom { life, .. } => life + if crate::tune::screen("fluid_smoke", 0.0) > 0.5 { 15.0 } else { 0.0 },
                BeatKind::Wilson { life, .. } => life,
                BeatKind::Shake { dur, .. } => dur,
                BeatKind::Burst { life, .. } => life,
            }
        })
        .fold(0.0, f64::max)
}

/// Whether a fireball's cloud has a stem of dust drawn up under it: where
/// the fireball touched the ground, and for a nuclear one in the air low
/// enough that its blast, reflected off the ground, raises the ground's
/// dust and its afterwinds draw it up (within six of its radii: a city
/// burst's stem; until 3 Dec only one touching the ground had one).
/// How far a fireball's hot gas has risen `t` s after it formed (m), as a
/// buoyant thermal (the critics' challenge, 8 Dec: the fireball rose at a
/// set 0.12 of its radius a second, too slow for a mushroom on screen, and
/// antimatter's core at 17 g):
/// - its buoyancy B = g Q / (rho c_p T), Q the heat its gas keeps (THERMAL_SHARE
///   of the yield, by kind), in the air at the ground (Earth's: 1.2 kg/m3,
///   1005 J/kg K, 288 K), g the body's pull;
/// - at first it rises no faster than a hot bubble can be pushed up, 2 g;
/// - then as a thermal in open air, sqrt(t): z = THERMAL_C B^1/4 t^1/2;
/// - levelling off in the air's layers at 3 (B / N^2)^1/4, N the air's
///   buoyancy frequency (Earth's 0.0115 per s, by the pull).
/// At 10 kt nuclear that is some 600 m by 10 s, 2.1 km by a minute, and
/// about 4.3 km at its top (the accuracy critic's sum: 4.6 km; Glasstone and
/// Dolan: 5.8 km).
pub(crate) fn thermal_rise(bm: &Boom, t: f64) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    let kt = kt_of(bm);
    let g = if bm.pull > 0.0 { bm.pull as f64 } else { 9.81 };
    let share = match bm.charge {
        Charge::Antimatter => THERMAL_SHARE[2],
        Charge::Kinetic => THERMAL_SHARE[3],
        _ if bm.nuclear => THERMAL_SHARE[0],
        _ => THERMAL_SHARE[1],
    };
    let b = g * share * kt * 4.184e12 / (1.2 * 1005.0 * 288.0);
    let n = 0.0115 * g / 9.81;
    let top = 3.0 * (b / (n * n)).powf(0.25);
    let c = THERMAL_C * b.powf(0.25);
    // (Where 2 g t, its speed pushed, meets c / 2 sqrt t, a thermal's.)
    let tc = (c / (4.0 * g)).powf(2.0 / 3.0);
    let z = if t < tc { g * t * t } else { g * tc * tc + c * (t.sqrt() - tc.sqrt()) };
    top * (z / top).tanh()
}

/// The share of a blast's yield its rising gas keeps as heat (see
/// `thermal_rise`): nuclear (after its flash and blast: 2e13 J at 10 kt,
/// the accuracy critic's), conventional, antimatter in the open (a quarter,
/// heating the air within some 50 m: its accuracy critic), kinetic.
const THERMAL_SHARE: [f64; 4] = [0.45, 0.3, 0.25, 0.2];
/// A thermal's rise in open air, z = THERMAL_C (B t^2)^1/4: a puff that
/// takes in the air round it as it climbs.
const THERMAL_C: f64 = 2.5;
/// A cloud that has risen past the drawn sky fades out as it goes on into
/// space, gone by this many times the sky's depth.
pub(crate) const SPACE_FADE: f64 = 2.5;

/// How long a fireball's cloud takes to climb most of the way (s): a third
/// of its life.
fn mushroom_tau(life: f64) -> f64 {
    (0.33 * life).max(12.0)
}

fn nuclear_stem(bm: &Boom, ball: f64) -> bool {
    bm.depth_m as f64 > -ball || (bm.nuclear && bm.depth_m as f64 > -6.0 * ball)
}

/// How long a buried blast's crater stays filled with its gas and dust
/// after its dome bursts (s), for a crater `half` m either side.
fn crater_fill_s(half: f64) -> f64 {
    // (Until its dust has cleared and settled: gone sooner, the crater lay
    // empty, clear sky, under the dust still over and round it; "fill the
    // crater bowl with smoke", Benjamin, 3 Dec.)
    // (As long as the base surge round it: the simulation's own reckoning.)
    use dft_sim::swarm::{SURGE_LIFE_S, SURGE_MPS, SURGE_RADII};
    SURGE_LIFE_S.max(4.0 * half * SURGE_RADII / SURGE_MPS)
}

/// A blast's beats, drawn `age` game seconds after it went off (and the
/// screen shaken), round the ground `gr`; `lift`, when its crater's ground
/// began to be lifted out (s after it went off) and how long that takes,
/// once the simulation has said (see `Lift`).
/// The game time each fluid smoke was last fed (by key): its frame's step.
static FLUID_T: std::sync::Mutex<Vec<(u64, f64, i64)>> = std::sync::Mutex::new(Vec::new());

/// The time since fluid smoke `key` was last fed (0 the first time).
pub(crate) fn fluid_dt(key: u64, now: f64) -> f64 {
    let mut v = FLUID_T.lock().unwrap();
    v.retain(|e| (now - e.1).abs() < 120.0);
    match v.iter_mut().find(|e| e.0 == key) {
        Some(e) => {
            let dt = (now - e.1).clamp(0.0, 0.25);
            e.1 = now;
            dt
        }
        None => {
            v.push((key, now, i64::MIN));
            0.0
        }
    }
}

/// Whether tick `k` of fluid smoke `key` is new (once each).
fn fluid_tick(key: u64, k: i64) -> bool {
    let mut v = FLUID_T.lock().unwrap();
    match v.iter_mut().find(|e| e.0 == key) {
        Some(e) if e.2 < k => {
            e.2 = k;
            true
        }
        _ => false,
    }
}

pub fn draw(pos: &mut Pos, col: &mut Col, v: &View, bm: &Boom, age: f64, gr: &Ground, lift: Option<(f64, f64)>) {
    let beats = recipe(bm);
    if beats.is_empty() {
        return;
    }
    let grid = v.mpp.ceil().max(1.0);
    let rr = bm.x.hypot(bm.y).max(1.0);
    let a0 = bm.y.atan2(bm.x);
    let g0 = (gr.at)(a0).unwrap_or(rr);
    // (The fluid smoke's switch, and the game's clock for its steps.)
    let fluid_on = crate::tune::screen("fluid_smoke", 0.0) > 0.5;
    let now_g = bm.t + age;
    // The ground `x` m along from over the blast, `z` m over it.
    let ground = |x: f64, z: f64| {
        let ga = a0 + x / g0;
        let g = (gr.at)(ga).unwrap_or(g0);
        (ga.cos() * (g + z), ga.sin() * (g + z))
    };
    let (l, b, r, t) = v.bounds();
    let seen = |p: (f64, f64), m: f64| p.0 > l - m && p.0 < r + m && p.1 > b - m && p.1 < t + m;
    let seed = bm.seed;
    let u = |k: u64| crate::rnd::unit(seed ^ 0xC1_7E, k);
    // Up (away from the body's middle) at a place.
    let up_at = |p: (f64, f64)| {
        let d = p.0.hypot(p.1).max(1.0);
        (p.0 / d, p.1 / d)
    };
    for (bi, beat) in beats.iter().enumerate() {
        let tt = age - beat.at;
        if tt < 0.0 {
            continue;
        }
        let key = bi as u64 * 1_000_003;
        // (DFT_HIDE: `v` the cavity's gas, `j` jets, `w` skirts, `m`
        // mushrooms, to see which beat draws what.)
        let letter = match beat.kind {
            BeatKind::Cavity { .. } => 'v',
            BeatKind::Jets { .. } => 'j',
            BeatKind::Skirt { .. } => 'w',
            BeatKind::Mushroom { .. } => 'm',
            _ => ' ',
        };
        if letter != ' ' && crate::fx::hidden(letter) {
            continue;
        }
        let _tspan2 = match beat.kind { BeatKind::Burst{..} => bevy::log::info_span!("fx b burst"), BeatKind::Cavity{..} => bevy::log::info_span!("fx b cavity"), BeatKind::Jets{..} => bevy::log::info_span!("fx b jets"), BeatKind::Skirt{..} => bevy::log::info_span!("fx b skirt"), BeatKind::Mushroom{..} => bevy::log::info_span!("fx b mushroom"), BeatKind::Wilson{..} => bevy::log::info_span!("fx b wilson"), _ => bevy::log::info_span!("fx b other") }.entered();
        match beat.kind {
            BeatKind::Burst { dx, dz, r, life } => {
                if tt > life {
                    continue;
                }
                let c = ground(dx, dz);
                if !seen(c, r * 2.0) {
                    continue;
                }
                let q = tt / life;
                // Growing fast, white-orange to black smoke, breaking up.
                let rr = r * (0.35 + 0.65 * (tt / (0.25 * life)).min(1.0).sqrt());
                let cl = crate::look::Cloud {
                    c,
                    up: up_at(c),
                    r: rr,
                    tall: 1.0,
                    low: 0.9,
                    heat: (0.15 + 1.0 * q).min(1.15),
                    pal: &crate::look::FIRE,
                    base: 0.2,
                    rag: 0.55,
                    holes: (q - 0.5).max(0.0) * 1.6,
                    alpha: (0.95 * crate::look::envelope(tt, life, 0.03, 0.4 * life)) as f32,
                    seed: seed ^ (0xB0_58 + bi as u64),
                    t: age,
                    blocks: 20_000.0,
                    grain_r: r * 1.35,
                    churn_r: r,
                };
                crate::look::cloud(pos, col, v, &cl, gr.under);
                if q < 0.4 {
                    let p = c;
                    crate::fx::emit(p.0, p.1, r * 2.5, [255.0, 170.0, 90.0], (1.0 - q / 0.4) as f32 * 0.6);
                }
            }
            BeatKind::Shake { px, dur } => {
                if tt < dur && seen((bm.x, bm.y), bm.size_m as f64 * 3.0 + 200.0) {
                    let k = 1.0 - tt / dur;
                    crate::fx::flash_now(0.0, px * (k * k) as f32);
                }
            }
            BeatKind::Skirt { x0, reach, speed, high, life, tint } => {
                let front = (speed * tt).min(reach);
                let end = reach / speed + life;
                if tt > end {
                    continue;
                }
                // (With the fluid smoke on, its dust poured into the fluid
                // over the ground (dustplume.rs) where the front passes,
                // not painted as puffs: Benjamin, 10 Dec, "sprites drawn
                // over the fluid sim".)
                if fluid_on {
                    let dtf = fluid_dt(key ^ 0x5C1A, now_g);
                    if dtf > 0.0 && front < reach {
                        let m = grid.max((reach * 0.006).round());
                        for i in 0..6u64 {
                            for sg in [-1.0, 1.0] {
                                let x = (front - u(key ^ (i * 3 + (tt * 60.0) as u64)) * speed * 0.15).max(0.0);
                                let fall = 1.0 - (x / reach).powi(2) * 0.7;
                                let p = ground(x0 + sg * x, 0.5 * m);
                                crate::dustplume::pour_amount(p.0, p.1, 3.0 * high * fall, 0.5 * high, m as f32, (2.5 * dtf) as f32);
                            }
                        }
                    }
                    continue;
                }
                let m = grid.max((reach * 0.006).round());
                // Puffs along the stretch the front has passed, each risen
                // and spread by how long since it passed, fading.
                let n = ((front / m) as u64).clamp(4, 900);
                // (Each of the world's own cells: look.rs rule 7.)
                let fm = crate::look::fine_m(v, 2.0 * n as f64, 2.0 * m, 120_000.0);
                for i in 0..n {
                    for sg in [-1.0, 1.0] {
                        let k = key + i * 2 + if sg > 0.0 { 1 } else { 0 };
                        let x = (i as f64 + u(k * 8)) / n as f64 * front;
                        let since = tt - x / speed;
                        if since < 0.0 || since > life {
                            continue;
                        }
                        let q = since / life;
                        let fall = 1.0 - (x / reach).powi(2) * 0.7;
                        let z = high * fall * (1.0 - (-since * 4.0).exp()) * (0.3 + 0.9 * u(k * 8 + 1));
                        let p = ground(x0 + sg * x, z + 0.5 * m);
                        if !seen(p, m) {
                            continue;
                        }
                        let (pal, cq) = if tint > 0.0 { (&crate::look::FIRE, 0.45 + 0.2 * u(k * 8 + 2)) } else { (&crate::look::DUST, u(k * 8 + 2)) };
                        let a = (0.75 * crate::look::envelope(since, life, 0.1, 0.6 * life)) as f32;
                        let s = m * (1.0 + 2.0 * q * u(k * 8 + 3)) * 1.4;
                        let up = up_at(p);
                        crate::look::puff(v, p, s, fm, up, pal, cq, a, seed ^ k, gr.under);
                    }
                }
            }
            BeatKind::Jets { half, n, high, dur, hot } => {
                let life = dur + 1.2;
                if tt > life {
                    continue;
                }
                let m = grid.max((high * 0.04).round());
                // (Each of the world's own cells: look.rs rule 7.)
                let fm = crate::look::fine_m(v, n as f64 * 40.0, 2.0 * m, 120_000.0);
                // (Once the dome has burst: over its crater, jets come up
                // from the crater's bottom, not from where the ground was,
                // and the dome's cracks are gone: Benjamin, 3 Dec.)
                let burst = bm.buried && age >= bm.t_vent as f64;
                let (hx, hd) = (bm.hole_m[0] as f64, bm.hole_m[1] as f64);
                let r_was = rr + bm.depth_m.max(0.0) as f64;
                for j in 0..n as u64 {
                    let k = key + j * 16;
                    let x = (u(k) * 2.0 - 1.0) * half;
                    let in_crater = burst && x.abs() < hx;
                    if in_crater && hot <= 0.0 {
                        continue;
                    }
                    // (From the crater's floor as the ground has it, open
                    // cell by cell down from where the ground lay; until 4
                    // Dec from a bowl of a set shape, in rock or over sky.)
                    let zb = if in_crater {
                        let ga = a0 + x / r_was;
                        let open_at = |z: f64| {
                            let g = r_was + z;
                            (gr.open)((ga.cos() * g).floor() as i64, (ga.sin() * g).floor() as i64)
                        };
                        // (Down by steps doubling, then halving: a big
                        // crater's jets looked hundreds of cells down each,
                        // every frame.)
                        if open_at(-0.5) {
                            let limit = hd * 1.6 + 2.0;
                            let mut s = 1.0;
                            while s < limit && open_at(-0.5 - s) {
                                s *= 2.0;
                            }
                            let (mut near, mut far) = (s / 2.0, s.min(limit));
                            while far - near > 1.0 {
                                let mid = 0.5 * (near + far);
                                if open_at(-0.5 - mid) {
                                    near = mid;
                                } else {
                                    far = mid;
                                }
                            }
                            Some(-0.5 - near)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    // (Where it is not open, rubble fallen back into it: from
                    // the ground's top there.)
                    let in_crater = zb.is_some();
                    let zb = zb.unwrap_or(0.0);
                    let ground = |xx: f64, z: f64| {
                        if in_crater {
                            let ga = a0 + xx / r_was;
                            (ga.cos() * (r_was + zb + z), ga.sin() * (r_was + zb + z))
                        } else {
                            ground(xx, z)
                        }
                    };
                    let start = u(k + 1) * dur * 0.6;
                    let js = tt - start;
                    if js < 0.0 {
                        continue;
                    }
                    let jl = dur - start + 0.8;
                    if js > jl {
                        continue;
                    }
                    let q = js / jl;
                    let top = high * (0.4 + 0.6 * u(k + 2)) * (1.0 - (-js * 3.0).exp());
                    let lean = (u(k + 3) - 0.5) * 0.25;
                    // (With the fluid smoke on, its dust poured into the
                    // fluid at its foot, rising as fast as it would have:
                    // only a hot jet's glowing foot painted.)
                    if fluid_on {
                        // (Up its whole column as it shoots up, not only at
                        // its foot: poured there, it was swallowed and never
                        // seen (cinematic critic, 10 Dec). Cold ground dust,
                        // falling back; a hot jet's gas hot.)
                        let dtf = fluid_dt(key ^ 0x7E75 ^ j, now_g);
                        if dtf > 0.0 && q < 0.7 {
                            let wv = 3.0 * high * (0.4 + 0.6 * u(k + 2)) * (-js * 2.0).exp();
                            for (f, z) in [(0.5, 0.15), (0.3, 0.5), (0.2, 0.85)] {
                                let p = ground(x + lean * top * z, top * z + 0.5 * m);
                                crate::dustplume::pour_hot(p.0, p.1, wv, 0.3 * high, m as f32, (6.0 * f * dtf) as f32, if hot > 0.0 { 1.2 } else { 0.0 }, 1.0);
                            }
                        }
                    }
                    // A column of blocks, thinning and spreading as it
                    // rises; flickering.
                    let steps = ((top / m) as u64).clamp(1, 60);
                    for s in 0..steps {
                        let z = (s as f64 + 0.5) / steps as f64 * top;
                        let spread = 1.0 + 2.0 * z / high.max(1.0);
                        let wob = (u(k + 4 + s % 7) - 0.5) * m * spread;
                        let p = ground(x + lean * z + wob, z);
                        if !seen(p, m * 3.0) {
                            continue;
                        }
                        let hz = (z / top.max(1e-6)) as f32;
                        if fluid_on && !(hot > 0.0 && hz < 0.6 * hot) {
                            continue;
                        }
                        let (pal, cq) = if hot > 0.0 && hz < 0.6 * hot {
                            (&crate::look::FIRE, 0.4 + 0.3 * (hz / (0.6 * hot).max(0.01)) as f64 + 0.3 * q)
                        } else {
                            (&crate::look::DUST, 0.2 + 0.6 * u(k + 5))
                        };
                        let a = (0.85 * crate::look::envelope(js, jl, 0.15, 0.6 * jl)) as f32 * (1.0 - 0.5 * hz);
                        crate::look::puff(v, p, m * spread * 1.4, fm, up_at(p), pal, cq, a, seed ^ (k + s), gr.under);
                    }
                    if hot > 0.0 && q < 0.5 {
                        let p = ground(x, top * 0.3);
                        crate::fx::emit(p.0, p.1, top * 0.6 + 4.0, [255.0, 190.0, 110.0], (0.8 * hot * (1.0 - 2.0 * q as f32)).max(0.0));
                    }
                }
            }
            BeatKind::Cavity { half, depth, rise, dur, hot } => {
                // The blast's gas (a nuclear charge's glowing plasma, a
                // conventional one's fume) in every open cell it reaches:
                // the room it blew round the charge, the gaps in the broken
                // rock and the shaft over it, the room under the rising
                // dome, the crater once the dome has burst; and boiling up
                // out of the crater's mouth, cooling and thinning over some
                // seconds. Painted in the open cells only, as the screen's
                // copy of the world has them (rects.rs `Z_GAS`), so in the
                // shape the ground has that frame, rock moving through it
                // drawn over it.
                // (Until 4 Dec a bowl of a set shape painted over the ground
                // where the crater was meant to be, its rim of flames tilted
                // with it over whatever the ground really did, and the deep
                // gas's light shining up through the rock: "an animated GIF
                // pasted on top", Benjamin.)
                let fill = crater_fill_s(half);
                let after = tt - dur;
                if after > fill {
                    continue;
                }
                let aq = (after / fill).max(0.0);
                let a_all = if after > 0.0 { crate::look::envelope(after, fill, 0.0, 0.3 * fill) } else { crate::look::envelope(tt, f64::INFINITY, 0.1, 0.0) } as f32;
                // The ground over the charge as it lay.
                let r0 = rr + depth;
                // (Its crater's middle: over the charge, or for a kinetic
                // strike half way along its channel.)
                let ac = a0 + bm.hole_x as f64 / r0;
                // How high the dome's top is over where the ground lay (from
                // when its ground began to go: see `Ejecta::rise_t`).
                let h = lift.map_or(0.0, |l| rise * (age - l.0).clamp(0.0, (beat.at + dur - l.0).max(0.0)));
                // The room the charge blew (its melted heart and more), and
                // how far out and down the gas can reach.
                let cav = (0.4 * bm.size_m as f64).max(3.0);
                // The room it really blew round itself (the simulation's
                // melt), where its gas is under the ground; as far as it
                // can reach (`cav`) only to size what is looked at. (The
                // gas filled every gap in the broken rock within 1.6 `cav`,
                // 90 m of a 100 kt charge, up to just under the ground, as
                // stripes of fire: 7 Dec.)
                let room = if bm.cavity_m > 0.0 { 1.3 * bm.cavity_m as f64 + 2.0 } else { 1.6 * cav };
                let wide = 1.3 * half.max(cav);
                let deep = depth + cav;
                let mid = (ac.cos() * (r0 - 0.5 * deep), ac.sin() * (r0 - 0.5 * deep));
                // (Its blocks sized for the most it reaches, the dome at its
                // highest: by how high the dome was that frame, they went a
                // size up all at once as it rose.)
                let reach = wide.max(0.5 * deep) + rise * dur + 0.3 * half;
                if !seen(mid, reach) {
                    continue;
                }
                let m = crate::look::block_m(v, mid, reach, 60_000.0);
                // The ground as made, along it (cheap to look up per cell).
                let step = m.max(1.0);
                let nx = ((2.0 * (wide + 2.0 * step)) / step).ceil() as usize + 2;
                let x_of = |i: usize| -wide - 2.0 * step + i as f64 * step;
                let lay: Vec<f64> = (0..nx)
                    .map(|i| {
                        let a = ac + x_of(i) / r0;
                        (gr.was)(a.cos() * r0, a.sin() * r0) - r0
                    })
                    .collect();
                let lay_at = |x: f64| {
                    let f = ((x + wide + 2.0 * step) / step).clamp(0.0, (nx - 1) as f64);
                    let i = (f.floor() as usize).min(nx - 2);
                    let k = f - i as f64;
                    lay[i] * (1.0 - k) + lay[i + 1] * k
                };
                // A point `x` m along the ground from over the crater's
                // middle, `z` m over the ground as it lay.
                let at = |x: f64, z: f64| {
                    let a = ac + x / r0;
                    let g = r0 + lay_at(x) + z;
                    (a.cos() * g, a.sin() * g)
                };
                let cell_of = |p: (f64, f64)| (p.0.floor() as i64, p.1.floor() as i64);
                // Where the crater is open at the ground as it lay (its
                // mouth): the gas boils up out of there, nowhere else.
                let mouth = if after > 0.0 {
                    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
                    for i in 0..nx {
                        let x = x_of(i);
                        if x.abs() > wide {
                            continue;
                        }
                        if [0.5, 1.5, 3.0].iter().any(|&d| {
                            let c = cell_of(at(x, -d));
                            (gr.open)(c.0, c.1)
                        }) {
                            lo = lo.min(x);
                            hi = hi.max(x);
                        }
                    }
                    (hi > lo).then_some((0.5 * (lo + hi), (0.5 * (hi - lo)).max(2.0)))
                } else {
                    None
                };
                let sc = 1.0 / (half * 0.12).max(1.0);
                // (With the fluid smoke on, what boils up out of the crater's
                // mouth once the dome has burst is poured into the fluid
                // there (dustplume.rs), hot, thinning over its first several
                // seconds, not painted over the ground: one cloud with the
                // blast's dust. Its gas under the ground and under the rising
                // dome, a slice through rock, stays as it was.)
                if fluid_on {
                    // (Its clock started before the burst, so it pours from
                    // the burst's first frame.)
                    let dtf = fluid_dt(key ^ 0xCA71, now_g);
                    if let Some((mc, mh)) = mouth {
                        let boil = (-after / 2.5).exp();
                        if dtf > 0.0 && boil > 0.02 {
                            for i in 0..6u64 {
                                let x = mc + (u(key ^ (i * 5 + (tt * 60.0) as u64)) - 0.5) * 1.6 * mh;
                                let p = at(x, 1.0);
                                // (Hot for a nuclear charge, warm for a chemical
                                // one: accuracy critic, 10 Dec.)
                                crate::dustplume::pour_hot(p.0, p.1, 4.0 + 0.6 * mh, 0.3 * mh, (0.25 * mh) as f32, (4.0 * boil * dtf) as f32, if hot > 0.0 { 1.2 } else { 0.25 }, if hot > 0.0 { 1.0 } else { 0.6 });
                            }
                        }
                    }
                }
                // How far it has cooled (a nuclear charge's: white-hot to red
                // over its first several seconds, then smoke and dust).
                let cool = if after > 0.0 { (after / (6.0 + 0.01 * half)).min(1.0) } else { 0.0 };
                // Whether a point (`x` along, `z` over the ground as it lay,
                // `d` m from the charge) is in the gas's reach under the
                // ground (`wob` its edge's roll, 0 to 1).
                // In its crater's bowl (the ground the dome lifts, then
                // throws out), by the crater's width and depth.
                let (bh, bd) = ((bm.hole_m[0] as f64).max(1.0), bm.hole_m[1] as f64);
                let in_bowl = |x: f64, z: f64| {
                    let f = x / bh;
                    f.abs() < 1.0 && z > -bd * (1.0 - f * f) - 2.0
                };
                let in_reach = |x: f64, z: f64, d: f64, wob: f64| {
                    let e = (x / wide).powi(2) + (z / deep).powi(2);
                    // (The room round the charge; once the dome has burst,
                    // its crater too: see `reach_c`.)
                    d < room * (0.8 + 0.2 * wob) || (e < 0.85 + 0.3 * wob && in_bowl(x, z))
                };
                let (l, b, r, t) = v.bounds();
                let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
                // (How high it can reach by the end of this tick: which
                // cells are open is worked out once a tick, see below.)
                let tick = (age * 10.0).floor() as i64;
                let h_c = lift.map_or(0.0, |l| rise * ((tick + 1) as f64 / 10.0 - l.0).clamp(0.0, (beat.at + dur - l.0).max(0.0)));
                let ztop = (0.9 * h_c.max(h)).max(mouth.map_or(0.0, |mo| 0.5 * (mo.1 + 0.3 * half)));
                for k in 0..=8 {
                    let x = (k as f64 / 4.0 - 1.0) * wide * 1.15;
                    for z in [-deep - cav, ztop + m] {
                        let q = at(x, z);
                        (x0, y0, x1, y1) = (x0.min(q.0), y0.min(q.1), x1.max(q.0), y1.max(q.1));
                    }
                }
                let (x0, y0, x1, y1) = (x0.max(l - m), y0.max(b - m), x1.min(r + m), y1.min(t + m));
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                let (i0, i1) = ((x0 / m).floor() as i64, (x1 / m).ceil() as i64);
                let (j0, j1) = ((y0 / m).floor() as i64, (y1 / m).ceil() as i64);
                // Its colour at depth `dz` (0 at the ground as it lay, 1 at
                // the bottom of its reach) or `hz` up its billows (0 to 1).
                let colour = |dz: f64, hz: f64, n: f64| -> [f32; 3] {
                    if hot > 0.0 && after <= 0.0 && hz > 0.25 {
                        // (Under the rising dome, over where the ground lay:
                        // its broken rock and dust, glowing only low down. A
                        // smooth half ball of fire there read as a fireball
                        // pasted on.)
                        crate::look::DUST.at(0.15 + 0.6 * hz + (n - 0.5) * 0.5)
                    } else if hot > 0.0 {
                        if cool < 1.0 {
                            let q = if hz > 0.0 { 0.4 + 0.35 * hz * hz } else { 0.1 + 0.3 * (1.0 - dz) } + 0.45 * cool + (n - 0.5) * 0.35;
                            crate::look::FIRE.at(q.clamp(0.0, 0.97))
                        } else {
                            crate::look::DUST.at(0.35 + 0.4 * dz + 0.3 * hz + (n - 0.5) * 0.5)
                        }
                    } else if after > 0.0 {
                        crate::look::FUME.at(0.2 + 0.4 * dz + (n - 0.5) * 0.5)
                    } else {
                        crate::look::DUST.at(n)
                    }
                };
                let cell = |ci: i64, cj: i64| -> Option<[f32; 4]> {
                    let (px, py) = ((ci as f64 + 0.5) * m, (cj as f64 + 0.5) * m);
                    let mut da = py.atan2(px) - ac;
                    if da > std::f64::consts::PI {
                        da -= std::f64::consts::TAU;
                    } else if da < -std::f64::consts::PI {
                        da += std::f64::consts::TAU;
                    }
                    let x = da * r0;
                    if x.abs() > wide * 1.15 {
                        return None;
                    }
                    let z = px.hypot(py) - r0 - lay_at(x);
                    // Churning up through it.
                    let n = dft_sim::noise::value(seed ^ 0xCA71, x * sc, z * sc - tt * 1.5) * 0.7 + dft_sim::noise::value(seed ^ 0xCA72, x * sc * 3.1, z * sc * 3.1 - tt * 3.0) * 0.3;
                    // (Breaking up as it thins, in patches.)
                    if aq > 0.6 && n < (aq - 0.6) * 2.5 {
                        return None;
                    }
                    let (c, a) = if z < 0.0 {
                        let d = (px - bm.x).hypot(py - bm.y);
                        let wob = dft_sim::noise::value(seed ^ 0xCA74, x * sc * 0.6, z * sc * 0.6);
                        if !in_reach(x, z, d, wob) {
                            return None;
                        }
                        // (Plasma fills it, whole cells, not a haze; fume and
                        // cooled dust are a gas, seen through in patches:
                        // drawn whole, a strike's crater stood full of pale
                        // sand.)
                        // (Thinning upward to nothing at where the ground lay,
                        // its top ragged: full up to there, a crater's smoke
                        // stood with a flat top along the old ground, a
                        // ghost of the hill it threw out; 7 Dec.)
                        let rise = ((-z) / (0.45 * bd.max(4.0 * m)) + 0.35 * (wob - 0.5)).clamp(0.0, 1.0);
                        let a = if hot > 0.0 && cool < 1.0 { 1.0 } else { crate::look::alpha_dither(0.6 * a_all * rise as f32, crate::look::patch(seed ^ 0xA1FB, ci, cj)) };
                        (colour((-z / deep).clamp(0.0, 1.0), 0.0, n + 0.25 * crate::look::patch(seed, ci, cj)), a)
                    } else {
                        // Over the ground as it lay: under the dome while it
                        // rises (only its room shows: the rock over it is
                        // drawn over it), and once burst boiling up out of
                        // the crater's mouth, the dome's shape gone in a
                        // couple of seconds.
                        let dome = {
                            let ew = (1.0 - (x / wide).powi(2)).max(0.0);
                            // (Under the rock it lifts, as thick as the charge
                            // was deep: to its full height, a kinetic rod's
                            // filled the rising rock, seen through its gaps
                            // as a yellow slab 100 m tall; 8 Dec.)
                            (0.9 * h * ew.powf(0.2) * (depth / depth.hypot(x).max(1e-6)).powf(dft_sim::swarm::SPALL_FALLOFF) - 0.9 * (-depth).max(0.0)).max(0.0)
                        };
                        let top = match mouth {
                            Some((mc, mh)) => {
                                let ew = 1.0 - ((x - mc) / mh).powi(2);
                                // (Rounded down to nothing at the mouth's ends: a
                                // floor of 0.15 there stood a kinetic rod's long
                                // crater's fire as a wall with sheer ends, 45 m
                                // and more; 8 Dec.)
                                let billow = if ew > 0.0 { 0.35 * ew.sqrt() * (mh + 0.3 * half) * (0.6 + 0.8 * dft_sim::noise::value(seed ^ 0xCA73, x * sc * 0.7, tt * 0.6)) } else { 0.0 };
                                (dome * (-after / 1.5).exp()).max(billow)
                            }
                            None if after > 0.0 => dome * (-after / 1.5).exp(),
                            None => dome,
                        };
                        // (Down to nothing by the edge of its reach, not cut
                        // off there in a straight line.)
                        let top = top * (1.0 - (x.abs() / (wide * 1.15)).powi(6)).max(0.0);
                        if z > top || (fluid_on && after > 0.0 && !(hot > 0.0 && cool < 1.0)) {
                            return None;
                        }
                        // Its top ragged.
                        let from_top = ((top - z) / m).floor();
                        if from_top < 2.0 && n < 0.3 + 0.2 * from_top {
                            return None;
                        }
                        // (Once burst and cooled, gone over a few seconds,
                        // thinning from its top: the cloud over the crater is
                        // the Mushroom's. Filled on for its crater's whole
                        // fill time, it sat over a strike's crater for 40 s as
                        // a flat-topped band in the old ground's shape; 7 Dec.)
                        let fade = if after > 0.0 && !(hot > 0.0 && cool < 1.0) { ((-after / 2.5).exp() * (1.2 - z / top.max(1e-6))).clamp(0.0, 1.0) as f32 } else { 1.0 };
                        let a = crate::look::alpha_dither(a_all * fade, crate::look::patch(seed ^ 0xA1FA, ci, cj));
                        (colour(0.0, (z / top.max(1e-6)).clamp(0.0, 1.0), n + 0.25 * crate::look::patch(seed, ci, cj)), a)
                    };
                    Some([c[0], c[1], c[2], a])
                };
                // The open cells in its reach, worked out once a tick (the
                // world changes ten times a second; looked up every frame,
                // a 10 Mt blast's tens of thousands of cells cost some 3 ms
                // a frame).
                let candidates = {
                    let key = [i0, i1, j0, j1, (m * 1024.0) as i64, tick];
                    let mut cache = GAS_OPEN.lock().unwrap_or_else(|e| e.into_inner());
                    match cache.get(&bm.seed) {
                        Some((k, c)) if *k == key => c.clone(),
                        _ => {
                            let reach_c = |ci: i64, cj: i64| -> bool {
                                let (px, py) = ((ci as f64 + 0.5) * m, (cj as f64 + 0.5) * m);
                                let mut da = py.atan2(px) - ac;
                                if da > std::f64::consts::PI {
                                    da -= std::f64::consts::TAU;
                                } else if da < -std::f64::consts::PI {
                                    da += std::f64::consts::TAU;
                                }
                                let x = da * r0;
                                if x.abs() > wide * 1.15 {
                                    return false;
                                }
                                let z = px.hypot(py) - r0 - lay_at(x);
                                if z < 0.0 && (x / wide).powi(2) + (z / deep).powi(2) > 1.2 && (px - bm.x).hypot(py - bm.y) > room {
                                    return false;
                                }
                                // Under where the ground lay, only the room
                                // round the charge, and once the dome has
                                // burst its crater's mouth: not a shaft or the
                                // gaps in the broken rock between. (Filled,
                                // they stood as tall stripes of fire down
                                // through the rock while the dome rose:
                                // Benjamin, 7 Dec.)
                                if z < -2.0 * m && (px - bm.x).hypot(py - bm.y) > room && !in_bowl(x, z) {
                                    return false;
                                }
                                z <= ztop + m
                            };
                            // Which blocks are open (one look each, a block
                            // round the box too), then those in reach open
                            // on at least three sides: not a crack a block
                            // wide. (Gas in every one-cell crack and the
                            // shaft down to the charge drew streaks all
                            // through the rock: Benjamin, 4 Dec.)
                            use rayon::prelude::*;
                            let (gw, gh) = ((i1 - i0 + 3) as usize, (j1 - j0 + 2) as usize);
                            let open_grid: Vec<bool> = crate::sim::draw_pool().install(|| {
                                (0..gw * gh)
                                    .into_par_iter()
                                    .map(|k| {
                                        let (ci, cj) = (i0 - 1 + (k % gw) as i64, j0 - 1 + (k / gw) as i64);
                                        (gr.open)(((ci as f64 + 0.5) * m).floor() as i64, ((cj as f64 + 0.5) * m).floor() as i64)
                                    })
                                    .collect()
                            });
                            // (Only open space wide both ways: see
                            // `look::wide_open`. Open on three sides of four
                            // until 7 Dec, which let slots two blocks wide
                            // through.)
                            let open_grid = crate::look::wide_open(&open_grid, gw, gh, crate::look::wide_min(m));
                            let og = |ci: i64, cj: i64| -> bool {
                                let (a, b) = (ci - (i0 - 1), cj - (j0 - 1));
                                a >= 0 && b >= 0 && (a as usize) < gw && (b as usize) < gh && open_grid[a as usize + b as usize * gw]
                            };
                            // (Over where the ground lay, before the dome has
                            // burst, only under the dome's rock: some ground
                            // over it. Where the rock had already been thrown
                            // off, it filled the open sky up to the dome's
                            // reckoned height, a kinetic rod's as a flat-topped
                            // yellow slab 100 m tall; 8 Dec.)
                            let roofed = |ci: i64, cj: i64| -> bool {
                                if after > 0.0 {
                                    return true;
                                }
                                let (px, py) = ((ci as f64 + 0.5) * m, (cj as f64 + 0.5) * m);
                                let d = px.hypot(py).max(1.0);
                                let up = (px / d, py / d);
                                let mut da = py.atan2(px) - ac;
                                if da > std::f64::consts::PI {
                                    da -= std::f64::consts::TAU;
                                } else if da < -std::f64::consts::PI {
                                    da += std::f64::consts::TAU;
                                }
                                let z = d - r0 - lay_at(da * r0);
                                if z <= m {
                                    return true;
                                }
                                let reach = (ztop - z).max(0.0) + 0.3 * h.max(h_c) + 3.0 * m;
                                let n = (reach / m).ceil() as i64;
                                (1..=n).any(|k| {
                                    let q = (px + up.0 * k as f64 * m, py + up.1 * k as f64 * m);
                                    !(gr.open)(q.0.floor() as i64, q.1.floor() as i64)
                                })
                            };
                            let c: std::sync::Arc<Vec<(i64, i64)>> = std::sync::Arc::new(crate::sim::draw_pool().install(|| {
                                (j0..j1)
                                    .into_par_iter()
                                    .flat_map_iter(|j| {
                                        (i0..=i1)
                                            .filter(move |&i| og(i, j) && reach_c(i, j) && roofed(i, j))
                                            .map(move |i| (i, j))
                                            .collect::<Vec<_>>()
                                    })
                                    .collect()
                            }));
                            if cache.len() > 32 {
                                cache.clear();
                            }
                            cache.insert(bm.seed, (key, c.clone()));
                            c
                        }
                    }
                };
                {
                    // Row by row on all the drawing threads, blocks of one
                    // colour side by side as one rectangle (as paint_rows).
                    use rayon::prelude::*;
                    let mut rows: Vec<(usize, usize)> = Vec::new();
                    let mut a = 0;
                    for k in 1..=candidates.len() {
                        if k == candidates.len() || candidates[k].1 != candidates[a].1 {
                            rows.push((a, k));
                            a = k;
                        }
                    }
                    // (Each row its own veil, put together after: pushed onto
                    // one shared list block by block, the threads queued for
                    // it, 5 ms a frame on a 10 Mt blast.)
                    let both: Vec<(Vec<[u32; 4]>, Vec<[u32; 4]>)> = crate::sim::draw_pool().install(|| {
                        rows.par_iter()
                            .map(|&(a, z)| {
                                let mut out = Vec::new();
                                let mut veil = Vec::new();
                                let mut run: Option<(i64, i64, i64, [f32; 4], [u8; 4])> = None;
                                for &(i, j) in &candidates[a..z] {
                                    let Some(c) = cell(i, j).filter(|c| c[3] > 0.004) else { continue };
                                    // (A thin veil of it over the rock in
                                    // the air too, so the dome's broken rock
                                    // is in the inferno, not pasted over it.)
                                    // (Only over where the ground lay: the
                                    // rock in the air is there.)
                                    let above = {
                                        let (px, py) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
                                        let mut da = py.atan2(px) - ac;
                                        if da > std::f64::consts::PI {
                                            da -= std::f64::consts::TAU;
                                        } else if da < -std::f64::consts::PI {
                                            da += std::f64::consts::TAU;
                                        }
                                        px.hypot(py) - r0 - lay_at(da * r0) > -2.0 * m
                                    };
                                    let va = if above { crate::look::alpha_dither(0.4 * c[3], crate::look::patch(seed ^ 0x5E1A, i, j)) } else { 0.0 };
                                    if va > 0.004 {
                                        veil.push(crate::paint::run_rec(v, i, i, j, m, [c[0], c[1], c[2], va]));
                                    }
                                    let key = [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, (c[3] * 255.0) as u8];
                                    match &mut run {
                                        Some(r) if r.1 + 1 == i && r.4 == key => r.1 = i,
                                        _ => {
                                            if let Some((i0, i1, j, c, _)) = run.take() {
                                                out.push(crate::paint::run_rec(v, i0, i1, j, m, c));
                                            }
                                            run = Some((i, i, j, c, key));
                                        }
                                    }
                                }
                                if let Some((i0, i1, j, c, _)) = run {
                                    out.push(crate::paint::run_rec(v, i0, i1, j, m, c));
                                }
                                (out, veil)
                            })
                            .collect()
                    });
                    let (mut recs, mut veil) = (Vec::new(), Vec::new());
                    for (a, b) in both {
                        recs.extend(a);
                        veil.extend(b);
                    }
                    crate::rects::put_all_gas(recs);
                    crate::rects::put_all_veil(veil);
                    // Where it is hot, for the rock in the air to glow in
                    // it (air.rs).
                    let heat = if hot > 0.0 { (1.0 - cool) * hot as f64 } else { 0.0 };
                    let c = at(0.0, 0.25 * ztop);
                    crate::look::inferno(crate::look::Inferno { x: c.0, y: c.1, r: wide + 0.6 * ztop, heat: heat as f32, smoke: (0.4 + 0.6 * aq.min(1.0)) as f32 * a_all });
                }
                // Its light: from its mouth, once it is out in the air, the
                // way any light here is laid (fx.rs). (Under the ground its
                // own colours are its glow: until 4 Dec a light deep down
                // lit the rock all round it, a glowing cone through solid
                // ground, and lights laid on its open cells lit the broken
                // rock round them the same way.)
                if hot > 0.0 && cool < 1.0 {
                    if let Some((mc, mh)) = mouth {
                        let k = (1.0 - cool) as f32 * a_all * hot;
                        let p = at(mc, 0.5 * mh);
                        crate::fx::emit(p.0, p.1, mh + 0.2 * half, [255.0, 160.0, 80.0], k);
                    }
                }
            }
            BeatKind::Mushroom { r, from, top, life, stem, smoke } => {
                // (The fluid's cloud kept a while past its life, unfed,
                // thinning out: cut off at `life` it vanished in a frame;
                // cinematic critic, 10 Dec.)
                let fluid = crate::tune::screen("fluid_smoke", 0.0) > 0.5;
                if tt > life + if fluid { 15.0 } else { 0.0 } {
                    continue;
                }
                let q = (tt / life).min(1.0);
                // Rising on, slowing (as it cools, its lift spent), and
                // spreading as it slows.
                let tau = mushroom_tau(life);
                let h = thermal_rise(bm, from + tt);
                // Into space, fading: gone by `top`, from the drawn sky's
                // edge (its cap's middle at the sky's top).
                let sky = top / SPACE_FADE;
                let space = (1.0 - ((h - sky) / (top - sky).max(1.0)).clamp(0.0, 1.0)) as f32;
                if space <= 0.0 {
                    continue;
                }
                // (Spreading as it slows: its cap flattens out wide at the top.)
                let spread = 1.0 + 1.6 * (1.0 - (-tt / (0.6 * tau)).exp());
                let up = (bm.x / rr, bm.y / rr);
                let c = (bm.x + up.0 * h, bm.y + up.1 * h);
                // (And at least a fifth of its height over the ground wide,
                // as a rising cloud draws in air: a fissure charge's pools,
                // half a kiloton each, climbed to 600 m as caps 25 m
                // across on long sticks; 8 Dec.)
                let rad = (r * spread).max(0.2 * (h - (g0 - rr).min(0.0)));
                if !seen(c, rad * 2.0 + h) {
                    continue;
                }
                // In over a moment (over the cooling fireball), out slowly,
                // breaking up (look.rs rule 5).
                let alpha = (0.92 * crate::look::envelope(tt, life, 1.2, 0.45 * life)) as f32 * space;
                // A stem of dust drawn up off the ground under it, as wide
                // as a third of the cap, up to under the cap.
                // (From the ground: under a burst in the air, the ground is
                // below where it went off. Drawn from there, an air burst's
                // stem hung in the sky.)
                let bot = (g0 - rr).min(0.0);
                // (Drawn up off the ground over some seconds, its top
                // rising to the cap: it stood there whole from one frame
                // to the next: Benjamin, 3 Dec.)
                // (By the real fireball's size: scaled up with the lever's
                // `fireball_size`, a movie cap's stem lagged far under it.)
                let fsz = crate::tune::spectacle(dft_sim::spectacle::Part::FireballSize).max(0.1);
                let rise_s = 4.0 + 0.04 * (rad / fsz).sqrt() * 10.0;
                let up_k = crate::look::envelope(tt, f64::INFINITY, rise_s, 0.0);
                // The fluid smoke (plume.rs; Benjamin, 9 Dec: "That fluid
                // smoke system is fantastic. Can we retrofit it into other
                // explosions?"): on trial behind `fluid_smoke` in
                // data/tune.toml. The rising cloud pours hot, dusty gas into a
                // fluid round the blast, with fresh knots churning its cap and
                // dust drawn up the stem off the ground; the fluid carries it
                // and paints it.
                if crate::tune::screen("fluid_smoke", 0.0) > 0.5 {
                    // The fluid smoke (plume.rs; Benjamin, 9 Dec: "That fluid
                    // smoke system is fantastic... retrofit it onto other
                    // explosion models"), on trial behind `fluid_smoke`.
                    // (10 Dec, three rounds of critics.) One plume, two
                    // tracers (`Source::tint`): the explosive's soot (0) and
                    // rock dust (1). The fireball's gas is poured in once,
                    // as knots, and kept (thinning over minutes: a real
                    // cloud stays opaque); its frame is carried up at the
                    // thermal's rise (`plume::carry`, `thermal_rise`), and
                    // within it the cloud is a ring seen in a slice: two
                    // cores at its flanks, the gas going up between them,
                    // out over the crown, down the rim and in under it
                    // (cinematic critic's challenge, round three: the ring's
                    // roll as its heartbeat), so the cap is wide, its rim
                    // curls under, and its knots can be followed round.
                    // Under it, dust drawn up off the ground into it; dirt
                    // raining out of it; laden knots thrown low to the
                    // sides. As it fades it breaks into holes across its
                    // body (`Style::shade_steps`).
                    let key = seed ^ 0xF1D0_5E0E;
                    let now = bm.t + age;
                    let dt = fluid_dt(key, now);
                    let mouth = ground(0.0, 0.0);
                    // (Tall enough for its top at its end, under the grid's
                    // thinning top edge (its top seventh): at 0.75 of its
                    // height at `life`, a kiloton's cloud rose into that edge
                    // at 50 s and was gone by 55, 13 s early, breaking up
                    // or not.)
                    let h_end = thermal_rise(bm, from + life + 15.0);
                    let reach = (thermal_rise(bm, from + life) * 0.75).max(rad * 3.0).max((h_end - bot + (2.6 * r).max(0.2 * (h_end - bot))) / 1.45).clamp(150.0, 6000.0);
                    let side = (-up.1, up.0);
                    // (Its middle where the body's wind has carried it.)
                    let c = {
                        let dr = crate::plume::drift(key);
                        (c.0 + dr.0, c.1 + dr.1)
                    };
                    let mut src: Vec<crate::plume::Source> = Vec::new();
                    let rise_v = ((thermal_rise(bm, from + tt + 0.5) - h) / 0.5).max(0.0);
                    // Its fire fading as it cools (a few tenths of a second
                    // at the lever's real end, with the fireball's life).
                    let glow = (-tt / (2.5 * crate::tune::spectacle(dft_sim::spectacle::Part::FireballLife))).exp() as f32;
                    let rnd = |k: u64| crate::rnd::unit(seed ^ 0xF1D1, k);
                    // How lopsided (the lever's `smoke_lean`; none real).
                    let lean = (crate::tune::spectacle(dft_sim::spectacle::Part::SmokeLean) as f64).clamp(0.0, 2.0);
                    // How much wake and second thermal (the lever's
                    // `smoke_wake`: none real, a TNT charge's heat being spent
                    // in its first tenth of a second).
                    let wake = crate::tune::unreal(dft_sim::spectacle::Part::SmokeWake).clamp(0.0, 2.0);
                    let strong = if rnd(899) < 0.5 { -1.0 } else { 1.0 };
                    let side_k = |sg: f64| if sg == strong { 1.0 } else { (1.0 - lean * (0.3 + 0.3 * rnd(900))).max(0.15) };
                    // The ring's two cores: at the cap's flanks, spreading out
                    // as it slows (its cap flattening).
                    let spread_c = 1.0 + 0.7 * (tt / tau).min(1.0);
                    let core_x = 0.6 * rad * spread_c;
                    let rc = 0.38 * rad;
                    let at_ = |x: f64, z: f64| (c.0 + side.0 * x + up.0 * z, c.1 + side.1 * x + up.1 * z);
                    let vel_ = |x: f64, z: f64| (side.0 * x + up.0 * z, side.1 * x + up.1 * z);
                    let dkey = key ^ 0xD127;
                    let _ = fluid_dt(dkey, now);
                    if dt > 0.0 {
                        if fluid_tick(key, 1) {
                            // The fireball's gas: knots in a wide, flattened
                            // body, thickest round the two cores.
                            for i in 0..150u64 {
                                let a = rnd(i * 3) * std::f64::consts::TAU;
                                // (Its outline lopsided and lobed, per shot, from
                                // its first frame: a round ball read as a weather
                                // balloon; cinematic critic, round four.)
                                let lobe = 1.0 + 0.22 * (2.0 * a + 6.3 * rnd(961)).sin() + 0.14 * (3.0 * a + 6.3 * rnd(962)).sin() + 0.1 * (5.0 * a + 6.3 * rnd(963)).sin();
                                let rr = 0.9 * rad * lobe * rnd(i * 3 + 1).sqrt();
                                let (x, z) = (a.cos() * rr * spread_c, a.sin() * rr);
                                // (Fuller on its strong side: not a mirror image.)
                                let x = if x * strong > 0.0 { x * (1.0 + 0.15 * lean) } else { x };
                                src.push(crate::plume::Source { at: at_(x, z), vel: (0.0, 0.0), r: rad * (0.11 + 0.15 * rnd(i * 5 + 7)), dust: 24.0, heat: glow, knot: true, load: 0.0, tint: 0.0 });
                            }
                            src.push(crate::plume::Source { at: c, vel: (0.0, 0.0), r: rad * 0.9, dust: 2.0, heat: 0.0, knot: false, load: 0.0, tint: 0.0 });
                            // Laden knots thrown out low to the sides at about
                            // 45 degrees, dark with soot and rock, to fall and
                            // run along the ground (critics: not one tame
                            // column).
                            for i in 0..8u64 {
                                let sg = if i % 2 == 0 { 1.0 } else { -1.0 };
                                let sp = rise_v.max(10.0) * (1.2 + 1.2 * rnd(40 + i));
                                let at = ground(sg * rad * 0.5, rad * 0.5);
                                let vel = (side.0 * sg * sp + up.0 * sp, side.1 * sg * sp + up.1 * sp);
                                src.push(crate::plume::Source { at, vel, r: rad * (0.35 + 0.2 * rnd(50 + i)), dust: 24.0, heat: 0.4 * glow, knot: true, load: 0.75 + 0.2 * rnd(60 + i) as f32, tint: 0.35 });
                            }
                        }
                        // The stem: dust drawn up off the ground into it,
                        // for as long as it draws air in (kiloton HE shots
                        // photograph with stems).
                        if stem && h - bot > rad * 0.6 {
                            let stem_life = if bm.nuclear { 0.75 * life } else { 0.8 * life };
                            let k_stem = crate::look::envelope(tt, stem_life, 0.5, 0.4 * stem_life) as f32;
                            if k_stem > 0.01 {
                                let sr = rad * 0.11;
                                let n = 10;
                                for i in 0..n {
                                    let z = bot + (h - rad * 0.15 - bot) * (i as f64 + 0.5) / n as f64;
                                    // (Drawn up the axis by the blast's own inflow,
                                    // dying over its first ten seconds or so; after
                                    // that the thermal's own flow (`plume::Hill`)
                                    // draws it: forced for most of its life, the
                                    // updraft was a hundred times too strong at the
                                    // ground; accuracy critic, round four.)
                                    // (And the thermal's wake: air drawn up just
                                    // behind the cap, at its speed there and dying
                                    // off over three cap radii below it, so the
                                    // stem's top stays drawn up into it and its foot
                                    // thins: driven only early, the stem broke away
                                    // from the cap; cinematic critic, round four.)
                                    // (Faster than the cap: a starting plume's
                                    // head moves at about 0.6 of the flow behind
                                    // it (Turner 1962); at the cap's own speed the
                                    // stem never reached it, Hill's vortex being
                                    // closed underneath.)
                                    let below = (h - rad * 0.15 - z).max(0.0);
                                    let vz = (rise_v * (0.9 + 0.6 * (i as f64 / n as f64)) * (-tt / 10.0).exp()).max(1.6 * wake * rise_v * (-below / (3.0 * rad)).exp());
                                    src.push(crate::plume::Source { at: (bm.x + up.0 * z, bm.y + up.1 * z), vel: (up.0 * vz, up.1 * vz), r: sr * 1.4, dust: 0.0, heat: 0.0, knot: false, load: 0.0, tint: 1.0 });
                                }
                                let at = ground(0.0, sr.max(4.0));
                                // (Dust lifted off the ground while the blast's
                                // inflow lasts: fed for most of its life, it piled
                                // up on the crater as a still lump; cinematic and
                                // art critics, round four.)
                                src.push(crate::plume::Source { at, vel: (0.0, 0.0), r: sr * 1.4, dust: 3.0 * k_stem * (-tt / 12.0).exp() as f32 * dt as f32, heat: 0.0, knot: false, load: 0.0, tint: 1.0 });
                                // Dust knots drawn up the stem into the ring, to
                                // be followed round (cinematic challenge).
                                let ks = (now * 1.2) as i64;
                                // (While the inflow lifts dust: born on the crater
                                // all its life, they gathered there as a still
                                // lump; cinematic and art critics, round four.)
                                let lift = (-tt / 12.0).exp();
                                if lift > 0.15 && fluid_tick(key ^ 0x57E5, ks) {
                                    src.push(crate::plume::Source { at: ground((rnd(ks as u64 * 13) - 0.5) * sr * 2.0, sr * 3.0), vel: (up.0 * rise_v * 0.8, up.1 * rise_v * 0.8), r: sr * 2.2, dust: 18.0 * k_stem * lift as f32, heat: 0.0, knot: true, load: 0.0, tint: 1.0 });
                                }
                            }
                            let _ = fluid_dt(key ^ 0x57E5, now);
                        }
                        // A second, smaller thermal up the stem a few seconds
                        // later, punching up through the cap's crown off its
                        // axis (leapfrogging rings: the cinematic critic's
                        // challenge, round four): ridden by its knots on an
                        // updraft that travels with it at twice the cap's
                        // speed, as the flow behind a starting plume's head
                        // outruns it.
                        if stem && wake > 0.05 {
                            let t2 = 8.0 + 7.0 * rnd(951);
                            let sg2 = if rnd(952) < 0.5 { -1.0 } else { 1.0 };
                            let x2 = sg2 * rad * (0.15 + 0.2 * rnd(953));
                            let z0 = bot + 0.45 * (h - bot);
                            let zb = z0 + (1.0 + wake) * rise_v.max(5.0) * (tt - t2);
                            if tt > t2 && zb < h + 0.5 * rad {
                                let b2 = (bm.x + side.0 * x2 + up.0 * zb, bm.y + side.1 * x2 + up.1 * zb);
                                let w2 = (1.0 + wake) * rise_v.max(5.0);
                                src.push(crate::plume::Source { at: b2, vel: (up.0 * w2, up.1 * w2), r: rad * 0.4, dust: 0.0, heat: 0.0, knot: false, load: 0.0, tint: 0.0 });
                                let kb = (now * 6.0) as i64;
                                if tt < t2 + 1.2 && fluid_tick(key ^ 0xB0B2, kb) {
                                    let j = rnd(kb as u64 * 17);
                                    let at = (b2.0 + side.0 * (j - 0.5) * rad * 0.3, b2.1 + side.1 * (j - 0.5) * rad * 0.3);
                                    src.push(crate::plume::Source { at, vel: (up.0 * w2, up.1 * w2), r: rad * (0.18 + 0.1 * rnd(kb as u64 * 17 + 1)), dust: 22.0, heat: 0.0, knot: true, load: 0.0, tint: 0.4 });
                                }
                            }
                            let _ = fluid_dt(key ^ 0xB0B2, now);
                        }
                        // Knots torn off the rim now and then, cooler as it
                        // cools.
                        // (Fewer and fainter once it starts to break up, none
                        // after a quarter of its life more: torn off to the
                        // end, a fresh knot hung on, a round ball beside
                        // the wisps.)
                        let kk = (now * 2.5) as i64;
                        let t_br = (0.5 * life).min(20.0);
                        let tail = (1.0 - (tt - t_br) / (0.25 * life)).min(1.0);
                        if tail > 0.0 && fluid_tick(key, kk) {
                            let sg = if rnd(kk as u64 * 7) < 0.5 { -1.0 } else { 1.0 };
                            let at = at_(sg * (core_x + rc), rc * (rnd(kk as u64 * 7 + 2) - 0.3));
                            let sv = sg * (0.3 + 0.5 * rnd(kk as u64 * 7 + 1)) * rise_v.max(4.0) * side_k(sg);
                            src.push(crate::plume::Source { at, vel: vel_(sv, -0.3 * rise_v), r: rad * 0.22, dust: 16.0 * (1.0 - q as f32).max(0.2) * tail as f32, heat: glow, knot: true, load: 0.0, tint: 0.0 });
                        }
                        // Dirt rain: rock lifted into the cloud falling back
                        // out of its underside as ragged streamers, lagging
                        // its rising frame by their load.
                        let kd = (now * 1.5) as i64;
                        if stem && tt < (0.6 * life).min(20.0) && fluid_tick(dkey, kd) {
                            let x = (rnd(kd as u64 * 11) - 0.5) * 2.0 * core_x;
                            src.push(crate::plume::Source { at: at_(x, -0.45 * rad), vel: vel_(0.0, -0.2 * rise_v), r: rad * (0.12 + 0.1 * rnd(kd as u64 * 11 + 1)), dust: 16.0, heat: 0.0, knot: true, load: 0.7, tint: 1.0 });
                        }
                    }
                    // (Its style first, so knots born now take it; the first
                    // frame makes the plume and pours nothing.)
                    let fl = crate::tune::spectacle(dft_sim::spectacle::Part::FireballLife) as f32;
                    let cap_style = crate::plume::Style { pal: if smoke > 0.66 { &crate::look::SOOT } else { &crate::look::DUST }, knot_own_s: (0.5 * life).min(20.0), drag: 0.9, stretch: 0.25, grow: 0.06, thin_s: 150.0, knot_cool_s: (0.4 * fl).clamp(0.1, 2.0), tone: 0.45, project: crate::tune::screen("fluid_project", 0.0) as usize, shade_steps: true, tint_fade_s: 6.0, knot_area_m2: crate::tune::screen("fluid_knot_area", 4.0e5), knot_r: 0.8, veil: 0.03 };
                    crate::plume::style(key, cap_style);
                    // (Its fine dust weightless in the gas: opaque dusty air is
                    // heavier than clear by about 1e-4 of g, and weighted as a
                    // plume's grit, the stem slumped onto the crater; accuracy
                    // critic, round four. Dirt rain falls as laden knots.)
                    // (All of it poured into the fluid as gas, no knots drawn as
                    // bodies of their own over it (`fluid_knots` 1 brings them
                    // back): Benjamin, 10 Dec: "I don't like those puffs of
                    // smoke coming off the muschroom cloud. it kind of usurps
                    // the fluid concept of the smoke"; "looks like there's
                    // sprites drawn over the fluid sim and it's ugly".)
                    if crate::tune::screen("fluid_knots", 0.0) < 0.5 {
                        let g = crate::tune::screen("fluid_gas_k", 0.3) as f32;
                        for s in src.iter_mut() {
                            if s.knot {
                                s.knot = false;
                                s.dust *= g;
                            }
                        }
                    }
                    // (With the smoke module on, a blast's cloud is made by its
                    // hot gas alone (drones.rs): these laid-down sources not.)
                    if !crate::smoke::on() {
                        crate::plume::feed(key, mouth, reach, now, &src, &[], 0.0, None, gr.open);
                    }
                    // (Fading out as the painted cloud does, over 15 s more,
                    // and into space by each block's own height.)
                    // (Fast in, slow out: thinning from about 20 s, its thin
                    // parts first: it held, then went in eight seconds; all
                    // three critics, round four. How long it lasts at the
                    // real end is `smoke_life`'s, for Benjamin.)
                    // (Then it breaks up into the air, from about 20 s to its
                    // end (`plume::disperse`): the body's wind on it from the
                    // start, still at the ground and growing with height; the
                    // air's eddies, its size and smaller, stretching it; its
                    // tears, from a texture carried in its gas, growing until
                    // it is rags and the rags go; thinning only as it spreads.
                    // Benjamin, 10 Dec: "it eventually becomes homogenous,
                    // hangs in the air doing nothing, and then just
                    // disappears"; the three critics, break-up round. How
                    // long it lasts is a game rule: a real one's dust stays
                    // for many minutes (`smoke_life`, for Benjamin).)
                    let t_br = (0.5 * life).min(20.0);
                    let over = life + 15.0 - t_br;
                    let h_br = thermal_rise(bm, from + t_br) - bot;
                    // (Its eddies its own size and smaller, which tear it, not three
                    // times it, which slid it about whole (cinematic and art
                    // critics, break-up round).)
                    crate::plume::disperse(key, now - tt + t_br, over, (2.6 * r).max(0.2 * h_br));
                    let fa = crate::look::envelope(tt, life + 15.0, 1.2, 0.1 * over) as f32;
                    crate::plume::fade(key, fa);
                    crate::plume::space(key, g0 + sky, g0 + top);
                    crate::plume::carry(key, (up.0 * rise_v, up.1 * rise_v));
                    // (Lifted by a rising thermal's own flow, Hill's
                    // vortex, as wide as its cap and spreading as it slows:
                    // the cloud rolls as one body, the ground's air stays
                    // still, and its axis draws a stem up; the accuracy
                    // critic's challenge, round three, in place of carrying
                    // the whole frame and of placed pushes.)
                    // (Lopsided by the lever's `smoke_lean`: its centre off to
                    // its strong side and its axis leaning that way, so the cap
                    // rolls over to one side; it reached only the rim knots;
                    // cinematic and art critics, round four.)
                    let lean_a = strong * 0.06 * lean;
                    let up_l = (up.0 * lean_a.cos() + side.0 * lean_a.sin(), up.1 * lean_a.cos() + side.1 * lean_a.sin());
                    let c_l = (c.0 + side.0 * strong * 0.15 * lean * rad, c.1 + side.1 * strong * 0.15 * lean * rad);
                    crate::plume::hill(key, Some(crate::plume::Hill { c: c_l, a: rad, wide: spread_c, u: rise_v, up: up_l }));
                    crate::plume::draw(v, grid.max(crate::look::grid_m(v)), now, gr.under, &[], &[], &[key]);
                    continue;
                }
                if stem && h - bot > rad * 0.6 && up_k > 0.02 {
                    let top = bot + (h - rad * 0.35 - bot) * up_k;
                    let mid_h = 0.5 * (top + bot);
                    let half_h = 0.5 * (top - bot);
                    let sr = rad * 0.22 * (0.7 + 0.3 * (tt / 6.0).min(1.0));
                    let sc = crate::look::Cloud {
                        c: (bm.x + up.0 * mid_h, bm.y + up.1 * mid_h),
                        up,
                        r: sr,
                        tall: (half_h / sr).max(1.0),
                        low: (half_h / sr).max(1.0),
                        heat: 0.3 + 0.5 * q,
                        pal: &crate::look::DUST,
                        base: 0.0,
                        rag: 0.6,
                        holes: (q - 0.3).max(0.0) * 1.2,
                        alpha: alpha * 0.85 * up_k.sqrt() as f32,
                        seed: seed ^ 0x57E4,
                        t: age,
                        blocks: 60_000.0,
                        // (Up to under the cap at its highest.)
                        grain_r: 0.5 * (thermal_rise(bm, from + life).min(top) - bot) * 1.35,
                        churn_r: r * 1.8 * 0.22,
                    };
                    crate::look::cloud(pos, col, v, &sc, gr.under);
                }
                // The cap: wide and flattened, a smoky grey-brown (an
                // explosive's black), lit from above.
                let cap = crate::look::Cloud {
                    c,
                    up,
                    r: rad,
                    tall: 0.62,
                    low: 0.5,
                    // (Its glow gone in a few seconds, to smoke; an
                    // explosive's black from the first.)
                    heat: ((0.78 + 0.1 * smoke) + 0.4 * tt / 5.0).min(1.15),
                    pal: &crate::look::FIRE,
                    // (Its last red gone over its first dozen seconds or
                    // so, to brown and grey smoke: with the heat alone its
                    // lumps kept glowing red patches for a minute and more
                    // (8 Dec; a real cloud's glow is gone in seconds). How
                    // long, with the fireball's life on the spectacle
                    // lever.)
                    base: 0.62 * (tt / (12.0 * crate::tune::spectacle(dft_sim::spectacle::Part::FireballLife))).clamp(0.0, 1.0),
                    rag: 0.45 + 0.3 * q,
                    holes: (q - 0.45).max(0.0) * 1.5,
                    alpha,
                    seed: seed ^ 0x4C0D,
                    t: age,
                    blocks: 160_000.0,
                    grain_r: r * 1.8 * 1.35,
                    churn_r: r * 1.4,
                };
                crate::look::cloud(pos, col, v, &cap, gr.under);
            }
            BeatKind::Wilson { front, lead, life, thick } => {
                if tt > life {
                    continue;
                }
                let rad = front.reach(lead + tt);
                let q = tt / life;
                // Quick to appear, quicker to clear from below.
                let a = (crate::look::envelope(tt, life, 0.1 * life, 0.5 * life)) as f32;
                // A band of cloud, never a line: at least a fourteenth of
                // its radius deep, in blocks a few across it, in clumps
                // along it (value noise, drifting). (Thin, for a small
                // charge it drew as an outline circle: 30 Nov.)
                // (A seventh: at a fourteenth, zigzagging by most of its
                // depth, a conventional charge's read as white lightning
                // round it; 8 Dec.)
                let th = thick.max(0.14 * rad);
                let up = (bm.x / rr, bm.y / rr);
                let side = (-up.1, up.0);
                // In the world's own cells (look.rs rule 7), row by row
                // across the band: as few as keep it to 150,000 on screen.
                // (In puffs a few metres across, it read as a string of
                // beads: 3 Dec.)
                let (l, b, r, t) = v.bounds();
                let area = (std::f64::consts::PI * rad * th).min((r - l) * (t - b));
                let m = crate::look::block_m(v, (bm.x, bm.y), (area / std::f64::consts::PI).sqrt(), 150_000.0);
                let (ri, ro) = ((rad - 1.5 * th).max(0.0), rad + 0.7 * th);
                let (j0, j1) = (((bm.y - ro).max(b - m) / m).floor() as i64, ((bm.y + ro).min(t + m) / m).ceil() as i64);
                let (il, ir) = (((l - m) / m).floor() as i64, ((r + m) / m).ceil() as i64);
                let span = |j: i64| {
                    let dy = (j as f64 + 0.5) * m - bm.y;
                    if dy.abs() >= ro {
                        return [(0, -1), (0, -1)];
                    }
                    let xo = (ro * ro - dy * dy).sqrt();
                    let xi = if dy.abs() < ri { (ri * ri - dy * dy).sqrt() } else { 0.0 };
                    let cut = |x0: f64, x1: f64| (((x0 / m).floor() as i64).max(il), ((x1 / m).ceil() as i64).min(ir));
                    // (One stretch where the band is solid across: two
                    // overlapping drew its blocks twice, a bright seam.)
                    if xi < 2.0 * m {
                        return [cut(bm.x - xo, bm.x + xo), (0, -1)];
                    }
                    [cut(bm.x - xo, bm.x - xi + m), cut(bm.x + xi - m, bm.x + xo)]
                };
                let cell = |i: i64, j: i64| -> Option<[f32; 4]> {
                    let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
                    let (dx, dy) = (x - bm.x, y - bm.y);
                    let rd = dx.hypot(dy);
                    let (h, s) = (dx * up.0 + dy * up.1, dx * side.0 + dy * side.1);
                    // Thickest just behind the front, ragged inside, and
                    // its front ragged too, in lumps at two sizes, drifting
                    // (cut at one radius, it drew as a smooth, shiny
                    // crescent: 8 Dec).
                    let along0 = (-s).atan2(h) * rad / (th * 2.5);
                    let jag = th * (0.75 * (dft_sim::noise::value(seed ^ 0x3154, along0 * 0.7, tt * 0.6) - 0.5) + 0.3 * (dft_sim::noise::value(seed ^ 0x3155, along0 * 3.0, tt * 1.3) - 0.5));
                    let depth = (rad + jag - rd) / th;
                    if !(0.0..1.0).contains(&depth) {
                        return None;
                    }
                    // (All round; it thins out evenly, block by block,
                    // not from the bottom first: cleared from below, an
                    // air burst's was gone just as it met the ground.)
                    let _ = q;
                    // (Round from the top, either way: where it wraps,
                    // at its bottom, is under the ground for most.)
                    let ang = (-s).atan2(h);
                    // In clumps along it, drifting, ragged at every size.
                    let along = ang * rad / (th * 2.5);
                    let g = crate::look::patch(seed ^ 0x3152, i, j);
                    let fine = dft_sim::noise::value(seed ^ 0x3153, along * 7.0, depth * 9.0 + tt * 2.0) - 0.5;
                    let clump = dft_sim::noise::value(seed ^ 0x3150, along, tt * 0.8) + 0.25 * fine;
                    if clump < 0.38 || dft_sim::noise::value(seed ^ 0x3151, along * 2.0, depth * 3.0 + tt) + 0.3 * fine < depth * 1.1 || (gr.under)(x, y) {
                        return None;
                    }
                    let w = crate::look::STEAM.at(depth * 0.7 + 0.3 * (g + 0.5));
                    // (A veil, fading inwards: solid across, it drew as a
                    // white ring.)
                    let al = a * ((clump - 0.38) / 0.3).min(1.0) as f32 * (0.75 - 0.6 * depth as f32);
                    Some([w[0], w[1], w[2], crate::look::alpha_dither(al, crate::look::patch(seed ^ 0xA1FA, i, j))])
                };
                crate::look::paint_rows(v, m, j0, j1, span, cell);
            }
        }
    }
}
