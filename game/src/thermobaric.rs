//! A thermobaric (fuel-air) charge on screen (docs/explosion-sequence.md,
//! "Thermobaric"), by the game's clock from the moment its burster pops:
//!
//! 1. its fuel sprays out into a wide, flat cloud hugging the ground, a
//!    dirty, shimmering haze billowing as it spreads;
//! 2. lit (a flash), a flame front races out through the cloud from the
//!    charge at a detonation's speed, the cloud behind it turning to fire;
//! 3. the whole cloud burns, then the fire rolls up into a towering, sooty
//!    fireball on a stem, glowing inside, black at its edges;
//! 4. the air rushes back in behind the blast, dragging dust low along the
//!    ground into its foot, and the ground under it is left scorched.
//!
//! With too little oxygen it is never lit: the cloud spreads, drifts and
//! thins away. Its air blast running out along the ground is drawn with
//! the others in drones.rs.
use crate::paint::{blob, dot_px, line, ramp, smooth, Col, Ground, Pos};
use crate::view::View;
use dft_sim::swarm::Boom;

/// How long its fireball burns and rises, and how long all of it is drawn
/// (game s at 10 kt; a little longer for more).
const BURN_S: f64 = 4.0;
const RISE_S: f64 = 10.0;
const LIFE_S: f64 = 25.0;

fn scale(kt: f64) -> f64 {
    (kt.max(0.1) / 10.0).powf(0.15)
}

/// How long after it went off something of a thermobaric charge is drawn
/// (game s; 0 for anything else).
pub fn life(bm: &Boom) -> f64 {
    if bm.cloud_m > 0.0 { LIFE_S * scale(kt_of(bm)) + bm.ignite_s as f64 } else { 0.0 }
}

/// Its yield, from its size (as drones.rs takes it).
pub fn kt_of(bm: &Boom) -> f64 {
    (bm.size_m as f64 / 2.2 / 14.0).powi(3)
}

/// Fire as it cools: white-hot, yellow, deep orange, dark red, soot.
fn fire(q: f32) -> [f32; 3] {
    ramp(&[(0.0, [1.0, 0.97, 0.85]), (0.12, [1.0, 0.82, 0.38]), (0.3, [0.98, 0.5, 0.14]), (0.5, [0.7, 0.22, 0.06]), (0.7, [0.3, 0.14, 0.09]), (1.0, [0.2, 0.17, 0.15])], q)
}

/// A thermobaric charge (one with a cloud), `age` game seconds after it went
/// off. `frame` changes every frame.
#[allow(clippy::too_many_arguments)]
pub fn draw(pos: &mut Pos, col: &mut Col, v: &View, bm: &Boom, age: f64, gr: &Ground, frame: u64) {
    let r_full = bm.cloud_m as f64;
    if r_full <= 0.0 || age < 0.0 {
        return;
    }
    let _ = frame;
    let kt = kt_of(bm);
    let sc = scale(kt);
    let h_full = bm.cloud_h as f64;
    let lit = bm.ignite_s as f64;
    let front = (bm.front_mps as f64).max(1.0);
    let seed = dft_sim::noise::hash((bm.x * 8.0) as i64 as u64, (bm.y * 8.0) as i64, (bm.t * 10.0) as i64, 0x7B_A1);
    let u = |k: u64| crate::rnd::unit(seed, k);
    let rr = bm.x.hypot(bm.y).max(1.0);
    let a0 = bm.y.atan2(bm.x);
    let g0 = (gr.at)(a0).unwrap_or(rr);
    let h = (rr - g0).max(0.0);
    // (Its cloud lies on the ground, or high up round the charge.)
    let base = (h - 0.5 * h_full).max(0.0);
    // A place `s` m along the ground from under the charge, `z` m up.
    let at = |s: f64, z: f64| {
        let ga = a0 + s / g0;
        let g = (gr.at)(ga).unwrap_or(g0);
        (ga.cos() * (g + z), ga.sin() * (g + z))
    };
    let spread_s = if lit > 0.0 { lit } else { (r_full / 150.0).min(6.0) };
    let k = (age / spread_s).clamp(0.0, 1.0);
    let rc = r_full * (0.15 + 0.85 * k.sqrt());
    let hc = h_full * (0.2 + 0.8 * k.powf(0.7));
    let burnt = if lit > 0.0 { lit + r_full / front } else { f64::INFINITY };
    let burn_s = BURN_S * sc;
    let rise_s = RISE_S * sc;
    let end = LIFE_S * sc + lit;
    // Thinning away at the end (unlit, it drifts off sooner).
    let fade = if lit > 0.0 { 1.0 - smooth((age - 0.6 * end) / (0.4 * end)) } else { 1.0 - smooth((age - spread_s) / 8.0) };
    if fade <= 0.0 {
        return;
    }
    // Rising: the fire lifting off into a cap on a stem.
    let kr = if age > burnt { ((age - burnt) / rise_s).clamp(0.0, 1.0) } else { 0.0 };
    let lift = h_full * 6.0 * sc * kr.powf(1.2);
    let cap_h = hc * (1.0 + 0.9 * kr);
    let cap_w = 1.0 - 0.45 * kr.sqrt();
    let churn = age * 0.4;

    // The cloud, and its fire: soft round puffs overlapping in a low dome
    // on the ground (billows, not a shape with points), churning slowly.
    // Each is coloured by where the flame front has got to: unlit fuel a
    // dirty pale haze; the front white-hot; behind it fire cooling to soot,
    // the middle staying hot longest.
    let colour = |px: f64, pz: f64, inner: f64, jit: f32| -> [f32; 4] {
        let d = px.hypot(pz - h);
        let t_lit = lit + d / front;
        if lit <= 0.0 || age < t_lit {
            return [0.64, 0.61, 0.53, 0.32 * fade as f32];
        }
        let since = age - t_lit;
        if since < 0.06 {
            return [1.0, 0.98, 0.9, 0.9 * fade as f32];
        }
        let q = (since / burn_s) as f32 * (0.5 + 0.8 * (1.0 - inner) as f32) + jit;
        let c = fire(q);
        // (Thinner as it turns to smoke.)
        let al = 0.85 - 0.3 * ((q - 0.6) / 0.4).clamp(0.0, 1.0);
        [c[0], c[1], c[2], al * fade as f32]
    };
    let n = 80u64;
    for i in 0..n {
        // Where in the dome (along, up; shares of its reach and height),
        // more of them low and in the middle.
        let sx = (u(400 + i * 8) * 2.0 - 1.0) * (0.25 + 0.75 * u(401 + i * 8));
        let room = (1.0 - sx * sx).max(0.05).sqrt();
        let sz = room * u(402 + i * 8).powf(1.5);
        let wob = (churn * (0.5 + u(403 + i * 8)) + u(404 + i * 8) * 6.3).sin();
        let px = sx * rc * cap_w + wob * 0.04 * rc;
        let pz = base + lift * (0.6 + 0.4 * sz) + sz * cap_h * 0.75;
        // Big enough to overlap: about the cloud's height across, more as
        // it rises and swells.
        let pr = (0.45 + 0.4 * u(405 + i * 8)) * cap_h.max(0.15 * rc) * (1.0 + 0.25 * kr);
        let inner = 1.0 - (sx.abs() * 0.7 + sz * 0.3);
        let mut c = colour(px, pz, inner, (u(406 + i * 8) as f32 - 0.5) * 0.12);
        let tint = 0.8 + 0.35 * u(407 + i * 8) as f32;
        c = [(c[0] * tint).min(1.0), (c[1] * tint).min(1.0), (c[2] * (0.9 + 0.2 * u(407 + i * 8) as f32)).min(1.0), c[3]];
        puff(pos, col, v, gr, at(px, pz), pr, c, seed ^ i);
    }
    // Its stem, once it rises: puffs of fire and smoke in a column from the
    // ground up into the cap, glowing low down, sooty higher.
    if kr > 0.0 {
        let top = base + lift;
        // (As many puffs as the column is tall for them: all of them
        // stacked in a short one built up into a dark blot in the middle of
        // the fire.)
        let m = ((top / (0.6 * rc * 0.16).max(1.0)) as u64).min(24);
        for i in 0..m {
            let f = (i as f64 + u(700 + i * 4)) / m as f64;
            let w = rc * 0.16 * (1.0 + 0.3 * kr) * (0.8 + 0.4 * u(701 + i * 4));
            let px = (u(702 + i * 4) - 0.5) * w * 0.6 + (churn * 0.7 + f * 5.0).sin() * w * 0.15;
            let pz = f * top;
            let q = 0.4 + 0.45 * f as f32 + 0.35 * kr as f32;
            let c = fire(q);
            let al = 0.45 * fade as f32;
            puff(pos, col, v, gr, at(px, pz), w, [c[0], c[1], c[2], al], seed ^ (1000 + i));
        }
    }

    // Its light, and the flash as it is lit.
    if lit > 0.0 && age >= lit {
        let glow = (1.0 - ((age - burnt).max(0.0) / burn_s)).clamp(0.0, 1.0) as f32;
        let (cx, cy) = at(0.0, base + lift + 0.5 * cap_h);
        crate::fx::emit(cx, cy, rc * 1.6, [255.0, 150.0, 60.0], 3.5 * glow * fade as f32);
        let fl = 1.0 - (age - lit) / 0.35;
        if fl > 0.0 {
            crate::fx::flash_now((0.7 * fl) as f32, ((6.0 + 7.0 * (kt * 10.0 + 1.0).log10()).min(26.0) * fl) as f32);
        }
    }

    // The air rushing back in behind the blast: dust dragged low along the
    // ground into its foot.
    if lit > 0.0 && age > burnt + 0.5 {
        let t = age - burnt - 0.5;
        if t < 5.0 {
            let n = ((r_full * 0.6) as u64).clamp(60, 300);
            for i in 0..n {
                let side = if u(300 + i * 4) < 0.5 { -1.0 } else { 1.0 };
                let from = r_full * (1.2 + 1.3 * u(301 + i * 4));
                let speed = r_full * (0.25 + 0.2 * u(302 + i * 4));
                let x = (from - speed * t).max(rc * 0.25);
                let z = 1.0 + (1.0 - x / from) * 6.0 * sc + u(303 + i * 4) * 3.0 * sc;
                let al = 0.5 * (1.0 - t / 5.0) * (t / 0.5).min(1.0);
                let (wx, wy) = at(side * x, z);
                dot_px(pos, col, v.to_screen(wx, wy), ((2.0 * sc) / v.mpp).max(1.0) as f32, [0.45, 0.38, 0.3, al as f32 * fade as f32]);
            }
        }
    }

    // The ground left scorched under where it burned.
    if lit > 0.0 && age > lit {
        let reach = (front * (age - lit)).min(r_full);
        let n = 60;
        let al = (0.6 * fade) as f32;
        for i in 0..n {
            let (sa, sb) = (-reach + 2.0 * reach * i as f64 / n as f64, -reach + 2.0 * reach * (i + 1) as f64 / n as f64);
            line(pos, col, v, at(sa, 0.3), at(sb, 0.3), (2.5 * sc) as f32 + 1.0, [0.07, 0.06, 0.05, al], [0.07, 0.06, 0.05, al]);
        }
    }
}

/// One soft round puff of radius `r` (m) at a world point: its colour `c`,
/// a little brighter in the middle and dark at the rim (so it reads as a
/// lump of smoke), fading to clear at its edge, unevenly; cut off at the
/// ground.
#[allow(clippy::too_many_arguments)]
fn puff(pos: &mut Pos, col: &mut Col, v: &View, gr: &Ground, at: (f64, f64), r: f64, c: [f32; 4], seed: u64) {
    if c[3] <= 0.01 || r <= 0.0 {
        return;
    }
    // (Too small to see as more than a dot: no shape for it.)
    if r / v.mpp < 1.5 {
        dot_px(pos, col, v.to_screen(at.0, at.1), 2.0, c);
        return;
    }
    let lump = |g: f64| 1.0 + 0.12 * ((g * 6.283 * 3.0) + (seed % 97) as f64).sin() + 0.06 * ((g * 6.283 * 5.0) + (seed % 31) as f64).sin();
    blob(pos, col, v, 4, 18, true, |f, g| {
        let a = g * std::f64::consts::TAU;
        let d = r * f * if f > 0.0 { lump(g) } else { 1.0 };
        (at.0 + a.cos() * d, at.1 + a.sin() * d)
    }, |_, _, f, _, x, y| {
        if (gr.under)(x, y) {
            return [0.0; 4];
        }
        let shade = 1.15 - 0.45 * f as f32;
        let al = c[3] * (1.0 - (f * f) as f32).max(0.0).powf(1.2);
        [(c[0] * shade).min(1.0), (c[1] * shade).min(1.0), (c[2] * shade).min(1.0), al]
    });
}
