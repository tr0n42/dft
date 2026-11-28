//! What sets an antimatter charge apart on screen (Benjamin, 27 Nov: "love
//! all of that"; docs/explosion-sequence.md, "Antimatter"). It gives off
//! radiation, not heat, so everything here is violet and white, never
//! orange:
//!
//! - the air its gamma rays light up glowing violet, then shrinking in on
//!   the core (the thin air at its edge recombines first);
//! - lightning struck up from the ground into the glow (the gamma rays
//!   knock electrons out of the air and part its charge, as at the first
//!   H-bomb tests, far more strongly);
//! - straight needles of light shot out from the core, and sparks
//!   twinkling across the glow where particle showers start;
//! - the camera speckled where particles strike it;
//! - the ground's skin flashed to dust and steam a long way round;
//! - a rust-brown haze of nitrogen dioxide hanging afterwards;
//! - and, before it goes off, its magnetic trap failing for a second: a
//!   crackling blue-white bubble that collapses into the flash (not
//!   physics: the device).
//!
//! The rest of the blast (its small white-hot core, the bits it throws)
//! is drawn with the others in drones.rs, in `violet` rather than fire's
//! colours.
use crate::view::View;
use bevy::prelude::*;
use dft_sim::swarm::Boom;
use std::f64::consts::TAU;
use std::sync::Mutex;

/// How long the glowing air is drawn (game s; really a few thousandths of
/// a second, drawn for seconds so it can be seen), and the haze after.
pub const GLOW_LIFE_S: f64 = 3.0;
pub const HAZE_LIFE_S: f64 = 30.0;
/// How long the trap takes to fail before the blast (real s).
pub const PRELUDE_S: f64 = 1.0;

type Pos = Vec<[f32; 3]>;
type Col = Vec<[f32; 4]>;

fn lin(c: [f32; 4]) -> [f32; 4] {
    let k = Color::srgba(c[0], c[1], c[2], c[3]).to_linear();
    [k.red, k.green, k.blue, k.alpha]
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Its colours as they fade (0 white .. 1 a dark, dusty violet), in place
/// of fire's white, yellow, orange, red and smoke: white-violet while hot,
/// then duller and darker (28 Nov: a clean bright violet left behind looked
/// like candy; the colour stays, the shine goes).
pub fn violet(q: f32) -> [f32; 3] {
    let stops: [(f32, [f32; 3]); 6] = [(0.0, [1.0, 1.0, 1.0]), (0.1, [0.86, 0.84, 1.0]), (0.25, [0.62, 0.52, 0.95]), (0.45, [0.46, 0.38, 0.62]), (0.7, [0.32, 0.27, 0.4]), (1.0, [0.18, 0.16, 0.21])];
    let q = q.clamp(0.0, 1.0);
    for w in stops.windows(2) {
        if q <= w[1].0 {
            let f = (q - w[0].0) / (w[1].0 - w[0].0);
            return [w[0].1[0] + (w[1].1[0] - w[0].1[0]) * f, w[0].1[1] + (w[1].1[1] - w[0].1[1]) * f, w[0].1[2] + (w[1].1[2] - w[0].1[2]) * f];
        }
    }
    stops[5].1
}

/// A line between two screen points (pixels from the window's middle),
/// `w` pixels wide, its colour going from `ca` to `cb`.
pub fn line_px(pos: &mut Pos, col: &mut Col, a: Vec2, b: Vec2, w: f32, ca: [f32; 4], cb: [f32; 4]) {
    if ca[3] <= 0.004 && cb[3] <= 0.004 {
        return;
    }
    let d = b - a;
    let len = d.length();
    if len < 0.01 {
        return;
    }
    let n = Vec2::new(-d.y, d.x) / len * (w * 0.5);
    let (ka, kb) = (lin(ca), lin(cb));
    for (p, k) in [(a + n, ka), (b + n, kb), (b - n, kb), (a + n, ka), (b - n, kb), (a - n, ka)] {
        pos.push([p.x, p.y, 0.0]);
        col.push(k);
    }
}

/// The same between two world points (m).
pub fn line(pos: &mut Pos, col: &mut Col, v: &View, a: (f64, f64), b: (f64, f64), w: f32, ca: [f32; 4], cb: [f32; 4]) {
    line_px(pos, col, v.to_screen(a.0, a.1), v.to_screen(b.0, b.1), w, ca, cb);
}

/// A square `px` pixels across at a screen point.
fn dot_px(pos: &mut Pos, col: &mut Col, s: Vec2, px: f32, c: [f32; 4]) {
    if c[3] <= 0.004 {
        return;
    }
    let h = (px * 0.5).max(0.5);
    let k = lin(c);
    for p in [(-h, -h), (h, -h), (h, h), (-h, -h), (h, h), (-h, h)] {
        pos.push([s.x + p.0, s.y + p.1, 0.0]);
        col.push(k);
    }
}

/// A disc of radius `r` (m) round a world point, smooth (rings of
/// triangles), coloured at each corner by `f(share of the radius, x, y)`.
fn disc(pos: &mut Pos, col: &mut Col, v: &View, c: (f64, f64), r: f64, f: impl Fn(f64, f64, f64) -> [f32; 4]) {
    let (rings, segs) = (16usize, 64usize);
    let corner = |ri: usize, si: usize| -> ([f32; 3], [f32; 4]) {
        let q = ri as f64 / rings as f64;
        let a = si as f64 / segs as f64 * TAU;
        let (x, y) = (c.0 + a.cos() * r * q, c.1 + a.sin() * r * q);
        let s = v.to_screen(x, y);
        ([s.x, s.y, 0.0], lin(f(q, x, y)))
    };
    let mut prev: Vec<([f32; 3], [f32; 4])> = (0..segs).map(|si| corner(0, si)).collect();
    for ri in 1..=rings {
        let ring: Vec<([f32; 3], [f32; 4])> = (0..segs).map(|si| corner(ri, si)).collect();
        for si in 0..segs {
            let sj = (si + 1) % segs;
            let (a, b, cc, d) = (prev[si], prev[sj], ring[sj], ring[si]);
            if a.1[3] + b.1[3] + cc.1[3] + d.1[3] <= 0.0 {
                continue;
            }
            for t in [a, b, cc, a, cc, d] {
                pos.push(t.0);
                col.push(t.1);
            }
        }
        prev = ring;
    }
}

/// The ground, as the screen has it: its distance from the centre by
/// direction, and whether a point is under it.
pub struct Ground<'a> {
    pub at: &'a dyn Fn(f64) -> Option<f64>,
    pub under: &'a dyn Fn(f64, f64) -> bool,
}

/// How long after it went off something of an antimatter charge in the
/// open is still drawn (game s; 0 for anything else).
pub fn life(bm: &Boom) -> f64 {
    if bm.glow_m > 0.0 { HAZE_LIFE_S } else { 0.0 }
}

/// An antimatter charge in the open (one whose air glows), `age` game
/// seconds after it went off; `kt` its yield. `frame` changes every frame
/// (for what twinkles).
#[allow(clippy::too_many_arguments)]
pub fn draw(pos: &mut Pos, col: &mut Col, v: &View, bm: &Boom, age: f64, kt: f64, gr: &Ground, frame: u64) {
    let glow_r = bm.glow_m as f64;
    if glow_r <= 0.0 || age < 0.0 {
        return;
    }
    let seed = dft_sim::noise::hash((bm.x * 8.0) as i64 as u64, (bm.y * 8.0) as i64, (bm.t * 10.0) as i64, 0xA_11);
    let u = |k: u64| crate::rnd::unit(seed, k);
    let rr = bm.x.hypot(bm.y).max(1.0);
    let (ux, uy) = (bm.x / rr, bm.y / rr);
    let a0 = bm.y.atan2(bm.x);
    let g0 = (gr.at)(a0).unwrap_or(rr);
    let h = (rr - g0).max(0.0);
    let o = (bm.x, bm.y);
    let k = (age / GLOW_LIFE_S).clamp(0.0, 1.0);
    // How far the glow reaches now: shrinking in on the core.
    let edge = glow_r * (1.0 - 0.85 * k.powf(0.6));

    // The glowing air, white-violet in the middle, deep violet at its edge,
    // cut off at the ground.
    if age < GLOW_LIFE_S {
        let fade = (age / 0.03).min(1.0) * (1.0 - k).powf(0.6);
        crate::fx::emit(bm.x, bm.y, edge * 1.3, [170.0, 140.0, 255.0], (3.5 * fade) as f32);
        disc(pos, col, v, o, edge, |f, x, y| {
            if (gr.under)(x, y) {
                return [0.0; 4];
            }
            let w = (1.0 - f).powi(3) as f32;
            [0.55 + 0.4 * w, 0.4 + 0.5 * w, 1.0, (fade * (0.3 + 0.6 * (1.0 - f).powf(1.5)) * (1.0 - f * f)) as f32]
        });
    }

    // Lightning, in the first second and a half: bolts from the ground up
    // into the glow, each flickering as it restrikes, with a fork or two.
    let bolts = (5.0 + 3.0 * (kt + 1.0).log10()).round().clamp(4.0, 14.0) as u64;
    let tang = (-uy, ux);
    for i in 0..bolts {
        let kk = 100 + i * 16;
        let t0 = 0.04 + 0.9 * u(kk);
        let dur = 0.18 + 0.15 * u(kk + 1);
        if age < t0 || age > t0 + dur {
            continue;
        }
        // (Restriking: dark for a frame now and then.)
        let ph = ((age - t0) * 24.0) as u64;
        if crate::rnd::unit(seed ^ ph.wrapping_mul(0x9E37_79B9), i) < 0.3 {
            continue;
        }
        let al = (1.0 - 0.6 * (age - t0) / dur) as f32;
        let side = if u(kk + 2) < 0.5 { -1.0 } else { 1.0 };
        let d = glow_r * (0.12 + 0.5 * u(kk + 3));
        let ga = a0 + side * d / g0;
        let gf = (gr.at)(ga).unwrap_or(g0);
        let foot = (ga.cos() * gf, ga.sin() * gf);
        let up = h + glow_r * (0.15 + 0.25 * u(kk + 4));
        let top = (bm.x - ux * h + ux * up + tang.0 * side * d * 0.3, bm.y - uy * h + uy * up + tang.1 * side * d * 0.3);
        let bolt = |pos: &mut Pos, col: &mut Col, from: (f64, f64), to: (f64, f64), n: u64, salt: u64, wk: f32| {
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let len = dx.hypot(dy).max(1e-6);
            let (px, py) = (-dy / len, dx / len);
            // (Wandering, as lightning does: each step off the last, then
            // brought back to end where it strikes.)
            let mut walk = vec![0.0; n as usize + 1];
            for j in 1..=n as usize {
                walk[j] = walk[j - 1] + (u(salt + j as u64) - 0.5) * len * 0.1 + (u(salt + 50 + j as u64) - 0.5) * len * 0.03;
            }
            let last = walk[n as usize];
            let mut pts = Vec::with_capacity(n as usize + 1);
            for j in 0..=n {
                let f = j as f64 / n as f64;
                let off = walk[j as usize] - last * f;
                pts.push((from.0 + dx * f + px * off, from.1 + dy * f + py * off));
            }
            for w in pts.windows(2) {
                line(pos, col, v, w[0], w[1], 9.0 * wk, [0.6, 0.5, 1.0, 0.18 * al], [0.6, 0.5, 1.0, 0.18 * al]);
                line(pos, col, v, w[0], w[1], 2.2 * wk, [0.93, 0.92, 1.0, al], [0.93, 0.92, 1.0, al]);
            }
            pts
        };
        let pts = bolt(pos, col, foot, top, 22, kk * 31, 1.0);
        // A fork or two off its middle.
        for b in 0..(1 + (u(kk + 5) * 2.0) as u64) {
            let j = 7 + (u(kk + 6 + b) * 9.0) as usize;
            let p = pts[j.min(pts.len() - 1)];
            let (dx, dy) = (top.0 - foot.0, top.1 - foot.1);
            let turn = if u(kk + 8 + b) < 0.5 { -0.6 } else { 0.6 };
            let (c, s) = (f64::cos(turn), f64::sin(turn));
            let to = (p.0 + (dx * c - dy * s) * 0.3, p.1 + (dx * s + dy * c) * 0.3);
            bolt(pos, col, p, to, 10, kk * 31 + 100 * (b + 1), 0.7);
        }
        let mid = pts[pts.len() / 2];
        crate::fx::emit(mid.0, mid.1, glow_r * 0.4, [190.0, 170.0, 255.0], 2.0 * al);
    }

    // Needles: straight streaks shot out from the core across the glow in
    // its first moments.
    for i in 0..100u64 {
        let t0 = 0.12 * u(500 + i * 3);
        let s = (age - t0) / 0.3;
        if !(0.0..=1.3).contains(&s) {
            continue;
        }
        let a = TAU * u(501 + i * 3);
        let (dx, dy) = (a.cos(), a.sin());
        let head = glow_r * s.min(1.0);
        let tail = (head - glow_r * 0.22).max(0.0);
        let hp = (bm.x + dx * head, bm.y + dy * head);
        let tp = (bm.x + dx * tail, bm.y + dy * tail);
        if (gr.under)(hp.0, hp.1) && (gr.under)(tp.0, tp.1) {
            continue;
        }
        let al = (1.0 - s / 1.3) as f32;
        line(pos, col, v, tp, hp, 1.6, [0.7, 0.75, 1.0, 0.0], [0.88, 0.92, 1.0, al]);
    }

    // Sparks twinkling across the glow, where showers start.
    if age < 1.6 {
        let tw = (age * 30.0) as u64;
        let p_on = 0.35 * (1.0 - age / 1.6);
        for i in 0..600u64 {
            if crate::rnd::unit(seed ^ tw.wrapping_mul(0x9E37_79B9_7F4A), i) > p_on {
                continue;
            }
            let r = edge * (0.05 + 0.95 * u(800 + i * 2).powf(0.8));
            let a = TAU * u(801 + i * 2);
            let (x, y) = (bm.x + a.cos() * r, bm.y + a.sin() * r);
            if (gr.under)(x, y) {
                continue;
            }
            dot_px(pos, col, v.to_screen(x, y), 2.0, [0.88, 0.88, 1.0, 0.9]);
        }
    }

    // The ground's skin flashed to dust and steam, as far round as its
    // gamma rays strike the ground hard enough, rising and drifting.
    let reach = ((0.5 * glow_r).powi(2) - h * h).max(0.0).sqrt();
    if reach > 5.0 && age < 3.0 {
        let n = ((reach * 0.5) as u64).clamp(40, 400);
        let scale = (kt / 10.0).powf(0.2);
        for i in 0..n {
            let d = (u(1200 + i * 4) * 2.0 - 1.0) * reach;
            let tt = age - 0.03 * u(1201 + i * 4);
            if tt < 0.0 {
                continue;
            }
            let q = tt / 3.0;
            let ga = a0 + d / g0;
            let g = (gr.at)(ga).unwrap_or(g0);
            let rise = (2.0 + 8.0 * u(1202 + i * 4)) * scale * (1.0 - (-tt * 2.0).exp()) + 0.5;
            let (x, y) = (ga.cos() * (g + rise), ga.sin() * (g + rise));
            let m = (1.5 + 3.0 * q) * scale;
            let al = (0.5 * (1.0 - q) * (1.0 - 0.5 * d.abs() / reach)) as f32;
            dot_px(pos, col, v.to_screen(x, y), (m / v.mpp) as f32, [0.82, 0.8, 0.78, al]);
        }
    }

    // The haze afterwards: rust-brown nitrogen dioxide where the glow was,
    // rising slowly and thinning away.
    if age > 0.6 && age < HAZE_LIFE_S {
        let ramp = smooth((age - 0.6) / 2.0);
        let out = 1.0 - smooth((age - 0.5 * HAZE_LIFE_S) / (0.5 * HAZE_LIFE_S));
        let am = 0.16 * ramp * out;
        let up = age * 1.5 + glow_r * 0.1;
        disc(pos, col, v, (bm.x + ux * up, bm.y + uy * up), glow_r * 0.7, |f, x, y| {
            if (gr.under)(x, y) {
                return [0.0; 4];
            }
            [0.55, 0.34, 0.22, (am * (1.0 - f * f)) as f32]
        });
    }

    // The camera struck by particles: speckles over the whole screen for
    // half a second, thickest round the blast.
    if age < 0.6 {
        let n = (900.0 * (1.0 - age / 0.6)) as u64;
        let s0 = v.to_screen(bm.x, bm.y);
        let (w, hh) = (v.w as f32, v.h as f32);
        let r = |j: u64| crate::rnd::unit(seed ^ frame.wrapping_mul(0xD1B5_4A32_D192_ED03), j) as f32;
        for i in 0..n {
            let s = if i % 2 == 0 {
                Vec2::new((r(i * 4) - 0.5) * w, (r(i * 4 + 1) - 0.5) * hh)
            } else {
                let g = |j: u64| r(i * 4 + j) + r(i * 4 + j + 7) + r(i * 4 + j + 13) - 1.5;
                s0 + Vec2::new(g(0) * 0.4 * w, g(1) * 0.4 * w)
            };
            dot_px(pos, col, s, if r(i * 4 + 2) < 0.3 { 2.0 } else { 1.0 }, [1.0, 1.0, 1.0, 0.85]);
        }
    }
}

/// The charge's magnetic trap failing before it goes off: where (m), how
/// big (m), and when it goes off (real s).
#[derive(Clone, Copy)]
pub struct Prelude {
    pub at: (f64, f64),
    pub r: f64,
    pub end: f64,
}

/// The one failing now, set by the test-blast panel.
pub static PRELUDE: Mutex<Option<Prelude>> = Mutex::new(None);

/// Draw the trap failing, if one is (`real`: real seconds now): a
/// shimmering blue-white bubble round the charge, arcs crackling over it,
/// sparks spitting off, collapsing to nothing as the charge goes off.
pub fn prelude(pos: &mut Pos, col: &mut Col, v: &View, real: f64) {
    let Ok(mut lock) = PRELUDE.lock() else { return };
    let Some(p) = *lock else { return };
    let s = (real - (p.end - PRELUDE_S)) / PRELUDE_S;
    if s > 1.05 {
        *lock = None;
        return;
    }
    if s < 0.0 {
        return;
    }
    drop(lock);
    let frame = (real * 30.0) as u64;
    let rnd = |j: u64| crate::rnd::unit(frame ^ 0xC0_11A5E, j);
    let shrink = if s > 0.85 { (1.0 - (s - 0.85) / 0.15).max(0.03) } else { 1.0 };
    let flick = (0.6 + 0.4 * rnd(0)) as f32;
    let r = p.r * (1.0 + 0.06 * (real * 40.0).sin()) * shrink;
    crate::fx::emit(p.at.0, p.at.1, r * 8.0 + 10.0, [150.0, 190.0, 255.0], 2.0 * flick * (1.0 + s as f32));
    disc(pos, col, v, p.at, r, |f, _, _| [0.6, 0.8, 1.0, 0.1 + 0.25 * (f * f) as f32 * flick]);
    // Its rim.
    let n = 48;
    for i in 0..n {
        let (a, b) = (i as f64 / n as f64 * TAU, (i + 1) as f64 / n as f64 * TAU);
        line(pos, col, v, (p.at.0 + a.cos() * r, p.at.1 + a.sin() * r), (p.at.0 + b.cos() * r, p.at.1 + b.sin() * r), 2.0, [0.75, 0.9, 1.0, 0.85 * flick], [0.75, 0.9, 1.0, 0.85 * flick]);
    }
    // Arcs crackling over it, new every frame.
    for k in 0..(3 + (s * 6.0) as u64) {
        let a = TAU * rnd(10 + k * 9);
        let span = 0.4 + 0.8 * rnd(11 + k * 9);
        let mut prev = (p.at.0 + a.cos() * r, p.at.1 + a.sin() * r);
        for j in 1..=6u64 {
            let aa = a + span * j as f64 / 6.0;
            let rj = r * (1.0 + 0.7 * (rnd(12 + k * 9 + j) - 0.3));
            let next = (p.at.0 + aa.cos() * rj, p.at.1 + aa.sin() * rj);
            line(pos, col, v, prev, next, 1.6, [0.9, 0.95, 1.0, 0.95], [0.9, 0.95, 1.0, 0.95]);
            prev = next;
        }
    }
    if rnd(99) < 0.35 {
        crate::fx::spark(p.at.0, p.at.1, 4, [170.0, 205.0, 255.0], r * 2.0 + 10.0);
    }
}
