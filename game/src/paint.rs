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
#[allow(dead_code)]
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

/// A line between two world points (m) drawn in the world's own blocks:
/// squares `side` m across (at least a metre and two pixels), snapped to
/// the grid, one each along it. (Smooth thin lines broke the rule that
/// everything is drawn in blocks: antimatter's lightning and gamma
/// streaks; 7 Dec.)
#[allow(clippy::too_many_arguments)]
pub fn block_line(pos: &mut Pos, col: &mut Col, v: &View, a: (f64, f64), b: (f64, f64), side: f64, c: [f32; 4]) {
    if c[3] <= 0.004 {
        return;
    }
    let m = side.max(1.0).max(2.0 * v.mpp);
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy);
    let n = ((len / (0.5 * m)).ceil() as usize).clamp(1, 4096);
    let px = (m / v.mpp) as f32;
    let mut last = (i64::MIN, i64::MIN);
    for k in 0..=n {
        let f = k as f64 / n as f64;
        let (x, y) = (a.0 + dx * f, a.1 + dy * f);
        let cell = ((x / m).floor() as i64, (y / m).floor() as i64);
        if cell == last {
            continue;
        }
        last = cell;
        let mid = ((cell.0 as f64 + 0.5) * m, (cell.1 as f64 + 0.5) * m);
        dot_px(pos, col, v.to_screen(mid.0, mid.1), px, c);
    }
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
/// direction, and whether a point is under it; whether a cell is open (the
/// screen's copy of the world, cell by cell); and how far from the centre
/// the ground lay as made, in the direction of a point.
pub struct Ground<'a> {
    pub at: &'a (dyn Fn(f64) -> Option<f64> + Sync),
    pub under: &'a (dyn Fn(f64, f64) -> bool + Sync),
    pub open: &'a (dyn Fn(i64, i64) -> bool + Sync),
    pub was: &'a (dyn Fn(f64, f64) -> f64 + Sync),
}

/// A hard-edged block on the ground's own grid: the square `m` metres a
/// side (on the grid of that size) holding the world point (x, y), on
/// whole pixels, as the ground and the effects are drawn.
pub fn cell_block(pos: &mut Pos, col: &mut Col, v: &View, x: f64, y: f64, m: f64, c: [f32; 4]) {
    let _ = (pos, col);
    block_at(v, x, y, m, c, false);
}

/// `cell_block`, with no mesh to hand (look.rs's puffs).
pub fn cell_block_over(v: &View, x: f64, y: f64, m: f64, c: [f32; 4]) {
    block_at(v, x, y, m, c, false);
}

/// The run of `m`-metre blocks `i0` to `i1` across in row `j` (on the
/// grid of that size), as one record for rects.rs, each placed as
/// `cell_block` would place it (a row of blocks of one colour as one
/// rectangle: look.rs's fine clouds).
pub fn run_rec(v: &View, i0: i64, i1: i64, j: i64, m: f64, c: [f32; 4]) -> [u32; 4] {
    let a = v.to_screen(i0 as f64 * m, j as f64 * m);
    let z = v.to_screen((i1 + 1) as f64 * m, (j + 1) as f64 * m);
    let (x0, y0) = (a.x.round(), a.y.round());
    let (x1, y1) = (z.x.round().max(x0 + 1.0), z.y.round().max(y0 + 1.0));
    crate::rects::record(x0, y0, x1, y1, c)
}

fn block_at(v: &View, x: f64, y: f64, m: f64, c: [f32; 4], under: bool) {
    if c[3] <= 0.004 {
        return;
    }
    let m = m.max(1.0);
    let (gx, gy) = ((x / m).floor() * m, (y / m).floor() * m);
    let a = v.to_screen(gx, gy);
    let z = v.to_screen(gx + m, gy + m);
    let (x0, y0) = (a.x.round(), a.y.round());
    let (x1, y1) = (z.x.round().max(x0 + 1.0), z.y.round().max(y0 + 1.0));
    // (An upright block: to the effect blocks' own buffer, rects.rs, not
    // the mesh `pos` and `col` are for.)
    if under {
        crate::rects::put_under(x0, y0, x1, y1, c);
    } else {
        crate::rects::put(x0, y0, x1, y1, c);
    }
}
