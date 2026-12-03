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
//! - `Cavity`: the hot gas and broken rock filling the room under a
//!   buried shot's rising dome (it rises as a blister on the gas under it;
//!   drawn without it, it floated over sky).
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
    /// Under the dome over a buried blast `depth` m down, over its crater
    /// `half` m either side and `hole` m deep: its top rising at `rise` m/s for `dur` s, then bursting; `hot`
    /// how much it glows (a nuclear charge's gas).
    Cavity { half: f64, depth: f64, hole: f64, rise: f64, dur: f64, hot: f32 },
    /// From the fireball (`r` m across, rising at `v` m/s, from `h0` m over
    /// the blast), for `life` s; `stem` whether
    /// dust is drawn up under it, `smoke` how dark (0 a nuclear cloud's
    /// grey-brown, 1 an explosive's black smoke). (A stem only where the
    /// fireball touched the ground.)
    Mushroom { r: f64, v: f64, h0: f64, life: f64, stem: bool, smoke: f64 },
    /// Round the blast in the air, at the air blast's front (leaving at
    /// `speed` m/s from `r0` m), for `life` s, `thick` m deep.
    Wilson { r0: f64, speed: f64, life: f64, thick: f64 },
    /// The screen shaking `px` pixels, dying away over `dur` s.
    Shake { px: f32, dur: f64 },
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
    let shake = |k: f32| ((3.0 + 5.0 * (kt * 10.0 + 1.0).log10()) as f32 * k).min(26.0);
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
        // The gas under the dome as it rises.
        if bm.dome_mps > 0.0 && tv > ts + 0.05 {
            let hot = if bm.nuclear || bm.charge == Charge::Antimatter { 1.0 } else { 0.0 };
            v.push(Beat { at: ts, kind: BeatKind::Cavity { half: (bm.hole_m[0] as f64).max(4.0), depth: bm.depth_m as f64, hole: (bm.hole_m[1] as f64).max(1.0), rise: bm.dome_mps as f64, dur: tv - ts, hot } });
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
    let ball = bm.fireball_m as f64;
    v.push(Beat { at: 0.0, kind: BeatKind::Shake { px: shake(if bm.nuclear || bm.charge == Charge::Antimatter { 1.0 } else { 0.8 }), dur: 0.6 + 0.2 * cb } });
    // What the fireball leaves (on a body with air, which is when there is
    // a fireball): its cloud, taking over as it cools, rising on.
    if ball > 0.0 && bm.charge != Charge::Antimatter {
        let life = crate::drones::fireball_life(bm);
        let tf = (bm.fireball_s as f64).max(0.01);
        // (As the fireball rises: see drones.rs.)
        let rate = ball * if bm.nuclear { 0.12 } else { 0.3 };
        let from = 0.6 * life;
        let h0 = rate * (from - tf).max(0.0);
        let (mlife, smoke) = if bm.nuclear { (25.0 + 3.0 * cb.min(30.0), 0.0) } else { (14.0 + 4.0 * cb.min(20.0), 1.0) };
        v.push(Beat { at: from, kind: BeatKind::Mushroom { r: ball * (1.2 + 0.8 * smoke), v: rate, h0, life: mlife, stem: nuclear_stem(bm, ball), smoke } });
    }
    if bm.air_m > 0.0 && ball > 0.0 && bm.charge != Charge::Antimatter {
        // The condensation shell: just behind the air blast's front once it
        // has left the fireball, there for about a second.
        let c = 340.0 * 1.15;
        v.push(Beat { at: 0.25 * cb.min(30.0) + 0.05, kind: BeatKind::Wilson { r0: ball * 1.05, speed: c, life: 0.7 + 0.25 * cb.min(20.0), thick: (ball * 0.18).max(3.0) } });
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
                BeatKind::Mushroom { life, .. } => life,
                BeatKind::Wilson { life, .. } => life,
                BeatKind::Shake { dur, .. } => dur,
            }
        })
        .fold(0.0, f64::max)
}

/// Whether a fireball's cloud has a stem of dust drawn up under it: where
/// the fireball touched the ground, and for a nuclear one in the air low
/// enough that its blast, reflected off the ground, raises the ground's
/// dust and its afterwinds draw it up (within six of its radii: a city
/// burst's stem; until 3 Dec only one touching the ground had one).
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
pub fn draw(pos: &mut Pos, col: &mut Col, v: &View, bm: &Boom, age: f64, gr: &Ground, lift: Option<(f64, f64)>) {
    let beats = recipe(bm);
    if beats.is_empty() {
        return;
    }
    let grid = v.mpp.ceil().max(1.0);
    let rr = bm.x.hypot(bm.y).max(1.0);
    let a0 = bm.y.atan2(bm.x);
    let g0 = (gr.at)(a0).unwrap_or(rr);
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
        match beat.kind {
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
                        let a = (0.75 * (1.0 - q * q)) as f32;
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
                    let zb = if in_crater { -hd * (1.0 - (x / hx).powi(2)) } else { 0.0 };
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
                        let (pal, cq) = if hot > 0.0 && hz < 0.6 * hot {
                            (&crate::look::FIRE, 0.4 + 0.3 * (hz / (0.6 * hot).max(0.01)) as f64 + 0.3 * q)
                        } else {
                            (&crate::look::DUST, 0.2 + 0.6 * u(k + 5))
                        };
                        let a = (0.85 * (1.0 - q)) as f32 * (1.0 - 0.5 * hz);
                        crate::look::puff(v, p, m * spread * 1.4, fm, up_at(p), pal, cq, a, seed ^ (k + s), gr.under);
                    }
                    if hot > 0.0 && q < 0.5 {
                        let p = ground(x, top * 0.3);
                        crate::fx::emit(p.0, p.1, top * 0.6 + 4.0, [255.0, 190.0, 110.0], (0.8 * hot * (1.0 - 2.0 * q as f32)).max(0.0));
                    }
                }
            }
            BeatKind::Cavity { half, depth, hole, rise, dur, hot } => {
                // (Nothing until the simulation says its ground is going.)
                let Some(lift) = lift.filter(|l| age >= l.0) else { continue };
                // Once the dome bursts, its gas and dust boil up out of the
                // whole crater, filling it from its bottom to over where the
                // ground was, cooling and thinning over some seconds. (Gone
                // 0.35 s after the burst, the crater lay empty round the
                // cloud over its middle: "voids on the sides", Benjamin,
                // 3 Dec.)
                let fill = crater_fill_s(half);
                let after = tt - dur;
                if after > fill {
                    continue;
                }
                let aq = (after / fill).max(0.0);
                let a_all = if after > 0.0 { if aq < 0.75 { 1.0 } else { 1.0 - (aq - 0.75) / 0.25 } } else { (tt / 0.08).min(1.0) };
                // The ground over the charge as it lay, and how high the
                // dome's top is over it (held at its edge).
                let r0 = rr + depth;
                // (From when its ground began to go: a big crater's, worked
                // out late, rises late; see `Ejecta::rise_t`.)
                let h = rise * (age - lift.0).clamp(0.0, (beat.at + dur - lift.0).max(0.0));
                let up = (bm.x / rr, bm.y / rr);
                let m = crate::look::block_m(v, (bm.x + up.0 * depth, bm.y + up.1 * depth), half + h + hole, 60_000.0);
                if !seen((bm.x + up.0 * depth, bm.y + up.1 * depth), half + h + hole + m) {
                    continue;
                }
                let sc = 1.0 / (half * 0.12).max(1.0);
                // (A little past the crater's edge, where the dome's rock is
                // lifted off the ground too: stopped at it, with its top
                // tapering to nothing there, a wedge of sky lay between the
                // gas and the dome's lifted flank: Benjamin, 3 Dec.)
                let wide = 1.15 * half;
                let nx = (wide / m).ceil() as i64;
                for i in -nx..=nx {
                    let x = (i as f64 + 0.5) * m;
                    let f = (x / half).abs();
                    let fw = (x / wide).abs();
                    if fw > 1.0 {
                        continue;
                    }
                    let e = (1.0 - f * f).max(0.0);
                    let ew = 1.0 - fw * fw;
                    // From the bottom of its crater (the ground lifted out
                    // of it) up into the dome's lowest layers, as far as
                    // the bottom of them has risen (see DOME_SWELL).
                    // (As far down as its ground has been lifted out, the
                    // top layer first: see `Lift`.)
                    // (Burst: down to the bottom of the whole bowl, a little
                    // past its edge, so no sky shows down its walls.)
                    let bot = if after > 0.0 { -hole * 1.05 * ew } else { -hole * e * ((age - lift.0) / lift.1.max(0.05)).clamp(0.0, 1.0) };
                    // (Up to about the top of the dome, which rises
                    // slower away from its middle as the ground's jump does
                    // and in pieces slower than its top: under its rock, so
                    // it shows only in the room under it and through its
                    // cracks.)
                    // (Up to the dome's underside right out to its rim: the
                    // rock over it hides what is above.)
                    let top = 0.9 * h * ew.powf(0.2) * (depth / depth.hypot(x).max(1e-6)).powf(dft_sim::swarm::SPALL_FALLOFF);
                    // (Burst: up over where the ground was, in billows.)
                    // (The dome's shape gone within a couple of seconds:
                    // held, the smoke stood in a smooth dome a minute.)
                    let top = if after > 0.0 { (top * (-after / 1.5).exp()).max((0.08 + 0.1 * ew) * half * (0.6 + 0.8 * dft_sim::noise::value(seed ^ 0xCA73, x * sc * 0.7, tt * 0.6))) } else { top };
                    if top <= bot {
                        continue;
                    }
                    let nz = ((top - bot) / m).ceil() as i64;
                    for j in 0..nz {
                        let z = top - (j as f64 + 0.5) * m;
                        let ang = a0 + x / r0;
                        let p = (ang.cos() * (r0 + z), ang.sin() * (r0 + z));
                        if !seen(p, m) {
                            continue;
                        }
                        // Churning up through it; its top ragged.
                        let n = dft_sim::noise::value(seed ^ 0xCA71, x * sc, z * sc - tt * 1.5) * 0.7 + dft_sim::noise::value(seed ^ 0xCA72, x * sc * 3.1, z * sc * 3.1 - tt * 3.0) * 0.3;
                        if j < 2 && n < 0.3 + 0.2 * j as f64 {
                            continue;
                        }
                        // (Breaking up as it thins.)
                        if aq > 0.7 && n < (aq - 0.7) * 2.0 {
                            continue;
                        }
                        let dd = ((top - z) / (top - bot).max(1.0)).min(1.0);
                        // (Dithered a step either way, as the ground is:
                        // look.rs rule 7.)
                        let n = n + 0.25 * crate::look::grain(seed, i, j);
                        let c = if hot > 0.0 && after > 0.0 {
                            // Burst: white-hot to red deep down, smoky over,
                            // cooling to smoke.
                            // (Hot for its first several seconds, then
                            // smoke and dust as long as it hangs there.)
                            let cool = (after / (6.0 + 0.01 * half)).min(1.0);
                            if cool < 1.0 || n > 0.75 {
                                crate::look::FIRE.at((0.62 - 0.3 * dd + 0.4 * cool + (n - 0.5) * 0.45).min(0.97))
                            } else {
                                crate::look::DUST.at(0.35 + 0.5 * dd + (n - 0.5) * 0.5)
                            }
                        } else if hot > 0.0 {
                            // Glowing deep down, dusty up under the rock.
                            crate::look::FIRE.at(0.88 - 0.3 * dd + 0.08 * (tt / dur).min(1.0) + (n - 0.5) * 0.4)
                        } else if after > 0.0 {
                            crate::look::FUME.at(0.2 + 0.4 * dd + (n - 0.5) * 0.5)
                        } else {
                            crate::look::DUST.at(n)
                        };
                        let a = crate::look::alpha_step(a_all as f32);
                        crate::paint::cell_block_under(v, p.0, p.1, m, [c[0], c[1], c[2], a]);
                    }
                }
                if hot > 0.0 {
                    let p = (bm.x + up.0 * depth * 0.8, bm.y + up.1 * depth * 0.8);
                    crate::fx::emit(p.0, p.1, half + h, [255.0, 150.0, 80.0], (1.2 * hot as f64 * a_all) as f32);
                }
            }
            BeatKind::Mushroom { r, v: rate, h0, life, stem, smoke } => {
                if tt > life {
                    continue;
                }
                let q = tt / life;
                // Rising on, slowing (as it cools, its lift spent), and
                // spreading as it slows.
                let tau = 12.0;
                let h = h0 + rate * tau * (1.0 - (-tt / tau).exp());
                let spread = 1.0 + 0.8 * (1.0 - (-tt / 10.0).exp());
                let up = (bm.x / rr, bm.y / rr);
                let c = (bm.x + up.0 * h, bm.y + up.1 * h);
                let rad = r * spread;
                if !seen(c, rad * 2.0 + h) {
                    continue;
                }
                // In over a moment (over the cooling fireball), out slowly,
                // breaking up (look.rs rule 5).
                let a_in = (tt / 0.8).min(1.0);
                let a_out = if q < 0.6 { 1.0 } else { 1.0 - (q - 0.6) / 0.4 };
                let alpha = (0.92 * a_in * a_out) as f32;
                // A stem of dust drawn up off the ground under it, as wide
                // as a third of the cap, up to under the cap.
                // (From the ground: under a burst in the air, the ground is
                // below where it went off. Drawn from there, an air burst's
                // stem hung in the sky.)
                let bot = (g0 - rr).min(0.0);
                if stem && h - bot > rad * 0.6 {
                    let top = h - rad * 0.35;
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
                        alpha: alpha * 0.85 * (tt / 2.5).min(1.0) as f32,
                        seed: seed ^ 0x57E4,
                        t: age,
                        blocks: 60_000.0,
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
                    base: 0.0,
                    rag: 0.45 + 0.3 * q,
                    holes: (q - 0.45).max(0.0) * 1.5,
                    alpha,
                    seed: seed ^ 0x4C0D,
                    t: age,
                    blocks: 160_000.0,
                };
                crate::look::cloud(pos, col, v, &cap, gr.under);
            }
            BeatKind::Wilson { r0, speed, life, thick } => {
                if tt > life {
                    continue;
                }
                let rad = r0 + speed * tt;
                let q = tt / life;
                // Quick to appear, quicker to clear from below.
                let a = ((q / 0.15).min(1.0) * (1.0 - q).powf(1.5)) as f32;
                // A band of cloud, never a line: at least a fourteenth of
                // its radius deep, in blocks a few across it, in clumps
                // along it (value noise, drifting). (Thin, for a small
                // charge it drew as an outline circle: 30 Nov.)
                let th = thick.max(0.07 * rad);
                let up = (bm.x / rr, bm.y / rr);
                let side = (-up.1, up.0);
                // In the world's own cells (look.rs rule 7), row by row
                // across the band: as few as keep it to 150,000 on screen.
                // (In puffs a few metres across, it read as a string of
                // beads: 3 Dec.)
                let (l, b, r, t) = v.bounds();
                let area = (std::f64::consts::PI * rad * th).min((r - l) * (t - b));
                let m = crate::look::block_m(v, (bm.x, bm.y), (area / std::f64::consts::PI).sqrt(), 150_000.0);
                let (ri, ro) = ((rad - th).max(0.0), rad);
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
                    // Thickest just behind the front, ragged inside.
                    let depth = (rad - rd) / th;
                    if !(0.0..1.0).contains(&depth) {
                        return None;
                    }
                    // Over the ground only (a half circle), clearing from
                    // the bottom first.
                    let (h, s) = (dx * up.0 + dy * up.1, dx * side.0 + dy * side.1);
                    let sin = h / rd.max(1e-6);
                    if sin <= 0.0 || (q > 0.5 && sin < (q - 0.5) * 1.6) {
                        return None;
                    }
                    let ang = h.atan2(s);
                    // In clumps along it, drifting, ragged at every size.
                    let along = ang * rad / (th * 2.5);
                    let g = crate::look::grain(seed ^ 0x3152, i, j);
                    let fine = dft_sim::noise::value(seed ^ 0x3153, along * 7.0, depth * 9.0 + tt * 2.0) - 0.5;
                    let clump = dft_sim::noise::value(seed ^ 0x3150, along, tt * 0.8) + 0.25 * fine;
                    if clump < 0.38 || dft_sim::noise::value(seed ^ 0x3151, along * 2.0, depth * 3.0 + tt) + 0.3 * fine < depth * 0.8 || (gr.under)(x, y) {
                        return None;
                    }
                    let w = crate::look::STEAM.at(depth * 0.7 + 0.3 * (g + 0.5));
                    let al = a * ((clump - 0.38) / 0.3).min(1.0) as f32 * (0.85 - 0.3 * depth as f32);
                    Some([w[0], w[1], w[2], crate::look::alpha_step(al)])
                };
                crate::look::paint_rows(v, m, j0, j1, span, cell);
            }
        }
    }
}
