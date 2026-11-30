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
//! - `Wilson`: the condensation shell, a white cloud in the air just behind
//!   the air blast's front that flashes into being and is gone within a
//!   second or so (Crossroads Able, Beirut 2020).
//! - `Shake`: the screen shaking, dying away (as a share of the blast's
//!   strength felt at the screen).
use crate::paint::{cell_block, Col, Ground, Pos};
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
        if tv > ts + 0.2 {
            v.push(Beat { at: ts + 0.35 * (tv - ts), kind: BeatKind::Jets { half: spall * 0.55, n: (8.0 + 6.0 * cb.min(20.0)) as u32, high: 6.0 + 9.0 * cb, dur: 0.65 * (tv - ts), hot: 0.0 } });
            // The burst: hot gas and glowing rock out of its middle, a
            // second thump.
            v.push(Beat { at: tv, kind: BeatKind::Jets { half: spall * 0.3, n: (6.0 + 4.0 * cb.min(20.0)) as u32, high: 12.0 + 16.0 * cb, dur: 0.6 + 0.2 * cb, hot: if bm.nuclear || bm.charge == Charge::Antimatter { 1.0 } else { 0.6 } } });
            v.push(Beat { at: tv, kind: BeatKind::Shake { px: shake(0.6), dur: 0.4 + 0.1 * cb } });
        }
        return v;
    }
    // In the open.
    let ball = bm.fireball_m as f64;
    v.push(Beat { at: 0.0, kind: BeatKind::Shake { px: shake(if bm.nuclear || bm.charge == Charge::Antimatter { 1.0 } else { 0.8 }), dur: 0.6 + 0.2 * cb } });
    if bm.air_m > 0.0 && ball > 0.0 && bm.charge != Charge::Antimatter {
        // The condensation shell: just behind the air blast's front once it
        // has left the fireball, there for about a second.
        let c = 340.0 * 1.15;
        v.push(Beat { at: 0.25 * cb.min(30.0) + 0.05, kind: BeatKind::Wilson { r0: ball * 1.05, speed: c, life: 0.7 + 0.25 * cb.min(20.0), thick: (ball * 0.18).max(3.0) } });
    }
    v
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
                        let c = if tint > 0.0 { crate::look::FIRE.at(0.45 + 0.2 * u(k * 8 + 2)) } else { crate::look::DUST.at(u(k * 8 + 2)) };
                        let a = (0.75 * (1.0 - q * q)) as f32;
                        let s = m * (1.0 + 2.0 * q * u(k * 8 + 3));
                        cell_block(pos, col, v, p.0, p.1, s, [c[0], c[1], c[2], a]);
                    }
                }
            }
            BeatKind::Jets { half, n, high, dur, hot } => {
                let life = dur + 1.2;
                if tt > life {
                    continue;
                }
                let m = grid.max((high * 0.04).round());
                for j in 0..n as u64 {
                    let k = key + j * 16;
                    let x = (u(k) * 2.0 - 1.0) * half;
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
                        let c = if hot > 0.0 && hz < 0.6 * hot {
                            crate::look::FIRE.at(0.1 + 0.5 * (hz / hot.max(0.01)) as f64)
                        } else {
                            crate::look::DUST.at(0.2 + 0.6 * u(k + 5) as f64)
                        };
                        let a = (0.85 * (1.0 - q)) as f32 * (1.0 - 0.5 * hz);
                        cell_block(pos, col, v, p.0, p.1, m * spread, [c[0], c[1], c[2], a]);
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
                // Gone a moment after the dome bursts (its gas out with it).
                let fade = 0.35;
                if tt > dur + fade {
                    continue;
                }
                let a_all = if tt > dur { 1.0 - (tt - dur) / fade } else { (tt / 0.08).min(1.0) };
                // The ground over the charge as it lay, and how high the
                // dome's top is over it (held at its edge).
                let r0 = rr + depth;
                // (From when its ground began to go: a big crater's, worked
                // out late, rises late; see `Ejecta::rise_t`.)
                let h = rise * (age - lift.0).clamp(0.0, (beat.at + dur - lift.0).max(0.0));
                let m = crate::look::block_m(v, half.max(h), 6_000.0);
                let up = (bm.x / rr, bm.y / rr);
                if !seen((bm.x + up.0 * depth, bm.y + up.1 * depth), half + h + hole + m) {
                    continue;
                }
                let sc = 1.0 / (half * 0.12).max(1.0);
                let nx = (half / m).ceil() as i64;
                for i in -nx..=nx {
                    let x = (i as f64 + 0.5) * m;
                    let f = (x / half).abs();
                    if f > 1.0 {
                        continue;
                    }
                    let e = 1.0 - f * f;
                    // From the bottom of its crater (the ground lifted out
                    // of it) up into the dome's lowest layers, as far as
                    // the bottom of them has risen (see DOME_SWELL).
                    // (As far down as its ground has been lifted out, the
                    // top layer first: see `Lift`.)
                    let bot = -hole * e * ((age - lift.0) / lift.1.max(0.05)).clamp(0.0, 1.0);
                    // (Up to about the top of the dome, which rises
                    // slower away from its middle as the ground's jump does
                    // and in pieces slower than its top: under its rock, so
                    // it shows only in the room under it and through its
                    // cracks.)
                    let top = 0.8 * h * e * (depth / depth.hypot(x).max(1e-6)).powf(dft_sim::swarm::SPALL_FALLOFF);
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
                        let dd = ((top - z) / (top - bot).max(1.0)).min(1.0);
                        let c = if hot > 0.0 {
                            // Glowing deep down, dusty up under the rock.
                            crate::look::FIRE.at(0.88 - 0.3 * dd + 0.08 * (tt / dur).min(1.0) + (n - 0.5) * 0.4)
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
            BeatKind::Wilson { r0, speed, life, thick } => {
                if tt > life {
                    continue;
                }
                let rad = r0 + speed * tt;
                let q = tt / life;
                // Quick to appear, quicker to clear from below.
                let a = ((q / 0.15).min(1.0) * (1.0 - q).powf(1.5)) as f32;
                let m = grid.max((thick * 0.25).round());
                let n = ((std::f64::consts::PI * rad / m) as u64).clamp(16, 1500);
                let up = (bm.x / rr, bm.y / rr);
                let side = (-up.1, up.0);
                for i in 0..n {
                    // Over the ground only (a half circle), in clumps.
                    let ang = (i as f64 + 0.5) / n as f64 * std::f64::consts::PI;
                    let clump = (u(key + i / 6) * 1.6).min(1.0);
                    if clump < 0.35 {
                        continue;
                    }
                    // (It clears from the bottom first.)
                    let low = ang.sin().min(1.0 - (ang - std::f64::consts::FRAC_PI_2).abs() / std::f64::consts::FRAC_PI_2);
                    if q > 0.5 && (ang.sin() as f64) < (q - 0.5) * 1.6 {
                        continue;
                    }
                    let _ = low;
                    for d in 0..3u64 {
                        let rd = rad - d as f64 * thick / 3.0 * u(key + i * 3 + d + 7_000);
                        let p = (bm.x + side.0 * ang.cos() * rd + up.0 * ang.sin() * rd, bm.y + side.1 * ang.cos() * rd + up.1 * ang.sin() * rd);
                        if !seen(p, m) {
                            continue;
                        }
                        let w = crate::look::STEAM.at(u(key + i * 3 + d));
                        cell_block(pos, col, v, p.0, p.1, m, [w[0], w[1], w[2], crate::look::alpha_step(a * clump as f32 * (0.8 - 0.2 * d as f32))]);
                    }
                }
            }
        }
    }
}
