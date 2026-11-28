//! Small drawing helpers for blasts drawn as smooth shapes rather than
//! blocks (antimatter.rs, fissure.rs): lines, dots, discs and blobs of
//! triangles, all into the booms mesh (positions in pixels from the
//! window's middle, colours linear).
use crate::view::View;
use bevy::prelude::*;
use std::f64::consts::TAU;

pub type Pos = Vec<[f32; 3]>;
pub type Col = Vec<[f32; 4]>;

/// An sRGB colour with alpha, as the mesh wants it (linear).
pub fn lin(c: [f32; 4]) -> [f32; 4] {
    let k = Color::srgba(c[0], c[1], c[2], c[3]).to_linear();
    [k.red, k.green, k.blue, k.alpha]
}

pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A colour along a list of stops (share 0 to 1, colour).
pub fn ramp(stops: &[(f32, [f32; 3])], q: f32) -> [f32; 3] {
    let q = q.clamp(0.0, 1.0);
    for w in stops.windows(2) {
        if q <= w[1].0 {
            let f = (q - w[0].0) / (w[1].0 - w[0].0).max(1e-6);
            return [w[0].1[0] + (w[1].1[0] - w[0].1[0]) * f, w[0].1[1] + (w[1].1[1] - w[0].1[1]) * f, w[0].1[2] + (w[1].1[2] - w[0].1[2]) * f];
        }
    }
    stops[stops.len() - 1].1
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
#[allow(clippy::too_many_arguments)]
pub fn line(pos: &mut Pos, col: &mut Col, v: &View, a: (f64, f64), b: (f64, f64), w: f32, ca: [f32; 4], cb: [f32; 4]) {
    line_px(pos, col, v.to_screen(a.0, a.1), v.to_screen(b.0, b.1), w, ca, cb);
}

/// A square `px` pixels across at a screen point.
pub fn dot_px(pos: &mut Pos, col: &mut Col, s: Vec2, px: f32, c: [f32; 4]) {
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

/// A smooth shape of `rings` x `segs` corners: `point(ring share, seg
/// share)` places each corner in the world (m), and `colour(ring, seg,
/// ring share, seg share, x, y)` colours it. Closed round (the last seg
/// joins the first) or open (a half dome on the ground). Ring 0 is the
/// middle: its corners should share one place and colour.
#[allow(clippy::too_many_arguments)]
pub fn blob(pos: &mut Pos, col: &mut Col, v: &View, rings: usize, segs: usize, closed: bool, point: impl Fn(f64, f64) -> (f64, f64), colour: impl Fn(usize, usize, f64, f64, f64, f64) -> [f32; 4]) {
    let n = if closed { segs } else { segs + 1 };
    let corner = |ri: usize, si: usize| -> ([f32; 3], [f32; 4]) {
        let (f, g) = (ri as f64 / rings as f64, si as f64 / segs as f64);
        let (x, y) = point(f, g);
        let s = v.to_screen(x, y);
        ([s.x, s.y, 0.0], lin(colour(ri, si, f, g, x, y)))
    };
    let mut prev: Vec<([f32; 3], [f32; 4])> = (0..n).map(|si| corner(0, si)).collect();
    for ri in 1..=rings {
        let ring: Vec<([f32; 3], [f32; 4])> = (0..n).map(|si| corner(ri, si)).collect();
        for si in 0..segs {
            let sj = if closed { (si + 1) % segs } else { si + 1 };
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

/// A disc of radius `r` (m) round a world point, coloured at each corner
/// by `f(share of the radius, x, y)`.
pub fn disc(pos: &mut Pos, col: &mut Col, v: &View, c: (f64, f64), r: f64, f: impl Fn(f64, f64, f64) -> [f32; 4]) {
    blob(
        pos,
        col,
        v,
        16,
        64,
        true,
        |q, g| {
            let a = g * TAU;
            (c.0 + a.cos() * r * q, c.1 + a.sin() * r * q)
        },
        |_, _, q, _, x, y| f(q, x, y),
    );
}

/// The ground, as the screen has it: its distance from the centre by
/// direction, and whether a point is under it.
pub struct Ground<'a> {
    pub at: &'a dyn Fn(f64) -> Option<f64>,
    pub under: &'a dyn Fn(f64, f64) -> bool,
}

/// One soft round puff of radius `r` (m) at a world point: its colour `c`,
/// a little brighter in the middle and dark at the rim (so it reads as a
/// lump of smoke), fading to clear at its edge, unevenly; cut off at the
/// ground.
#[allow(clippy::too_many_arguments)]
pub fn puff(pos: &mut Pos, col: &mut Col, v: &View, gr: &Ground, at: (f64, f64), r: f64, c: [f32; 4], seed: u64) {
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

/// A hard-edged block on the ground's own grid: the square `m` metres a
/// side (on the grid of that size) holding the world point (x, y), on
/// whole pixels, as the ground and the effects are drawn.
pub fn cell_block(pos: &mut Pos, col: &mut Col, v: &View, x: f64, y: f64, m: f64, c: [f32; 4]) {
    if c[3] <= 0.004 {
        return;
    }
    let m = m.max(1.0);
    let (gx, gy) = ((x / m).floor() * m, (y / m).floor() * m);
    let a = v.to_screen(gx, gy);
    let z = v.to_screen(gx + m, gy + m);
    let (x0, y0) = (a.x.round(), a.y.round());
    let (x1, y1) = (z.x.round().max(x0 + 1.0), z.y.round().max(y0 + 1.0));
    let k = lin(c);
    for p in [(x0, y0), (x1, y0), (x1, y1), (x0, y0), (x1, y1), (x0, y1)] {
        pos.push([p.0, p.1, 0.0]);
        col.push(k);
    }
}
