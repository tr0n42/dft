//! The look of everything a blast throws into the air: one set of rules and
//! painters every kind of charge draws through (docs/explosion-rules.md),
//! so a fix to how fire, plasma, dust or smoke looks is made once, here,
//! and a new kind of charge picks a palette and a shape, not a new way of
//! drawing. (Each kind drawn its own way, the same fights came back with
//! each: a fireball "smudgy", an antimatter core "a toy pinwheel", a crack
//! "vector art": Benjamin, 30 Nov.)
//!
//! The rules:
//! 1. Everything is hard-edged blocks on the world's grid, as the ground
//!    is: no smooth gradients, soft discs or lines (the art rule).
//! 2. A block's size follows the thing it belongs to (a share of its size)
//!    and the zoom (never under a pixel), so a cloud is a few thousand
//!    blocks at any size, never a smear and never a wall of tiles.
//! 3. Colour comes in steps down a named palette (fire, plasma, dust,
//!    fume, steam), by how hot each block is: hottest at the heart, cooling
//!    at the edge and with age. Opacity comes in steps too.
//! 4. Slow churn: what a cloud is made of drifts and boils by the game's
//!    clock (value noise), never spins.
//! 5. Fast in, slow out: things reach full size quickly and fade slowly,
//!    breaking up from the edge into holes as they go.
//! 6. Lit from above: a cloud's top a step lighter, its underside a step
//!    or two darker (in its own shadow), so it reads as a mass, not a
//!    flat shape.
//! 8. Nothing pops: everything comes in and goes out over time, never in
//!    a frame (`envelope`), and its opacity, still in quarters, is
//!    dithered block by block (`alpha_dither`), so a fading cloud thins
//!    out a block at a time, not in four steps over the whole of it.
//!    (Benjamin, 3 Dec: "certain elements just jarringly stop or start",
//!    "I can clearly see the steps of the explosions as they end".)
//! 7. The world's own grain: blocks are the ground's cells as drawn (a
//!    metre, or a pixel zoomed out), as fine as the ground beside them,
//!    and coarser only as far as needed to keep what is on screen to a
//!    few hundred thousand; the churn goes down to a few blocks across in
//!    finer and finer turns, and each block's colour is dithered a step
//!    either way, as the ground's rock is. (A blast's blocks were a share
//!    of its size, a few thousand to a cloud: a 10 Mt fireball's were 15
//!    to 30 pixels across, a 1 Gt cloud's smoke a wall of grey tiles,
//!    against ground drawn a pixel a cell: Benjamin, 3 Dec, "jarring
//!    against the detail built into the world itself".)
use crate::paint::{cell_block, Col, Pos};
use rayon::prelude::*;
use crate::view::View;
use dft_sim::noise::value;

/// A palette: colours in order from hottest (q = 0) to coolest (q = 1),
/// taken in hard steps (sRGB 0-1).
pub struct Palette(pub &'static [[f32; 3]]);

impl Palette {
    /// The colour at `q` (0 to 1), in steps.
    pub fn at(&self, q: f64) -> [f32; 3] {
        let n = self.0.len();
        let i = ((q.clamp(0.0, 0.9999)) * n as f64) as usize;
        self.0[i.min(n - 1)]
    }
}

/// Fire: white-hot, pale yellow, yellow, orange, red, dark red-brown,
/// smoke, grey smoke.
pub const FIRE: Palette = Palette(&[
    [1.0, 1.0, 0.94],
    [1.0, 0.93, 0.62],
    [1.0, 0.8, 0.32],
    [1.0, 0.56, 0.16],
    [0.82, 0.27, 0.08],
    [0.45, 0.15, 0.08],
    [0.27, 0.22, 0.2],
    [0.38, 0.36, 0.35],
]);

/// Antimatter's plasma: white, lilac, violet, deep violet, dull purple,
/// dusky, a grey-violet haze. Never fire's colours.
pub const PLASMA: Palette = Palette(&[
    [1.0, 1.0, 1.0],
    [0.9, 0.86, 1.0],
    [0.74, 0.64, 1.0],
    [0.52, 0.38, 0.92],
    [0.38, 0.24, 0.66],
    [0.27, 0.19, 0.42],
    [0.3, 0.27, 0.36],
]);

/// Rock dust, light (lit) to dark (in its own shadow).
pub const DUST: Palette = Palette(&[[0.7, 0.65, 0.57], [0.63, 0.58, 0.5], [0.56, 0.51, 0.44], [0.49, 0.45, 0.39], [0.42, 0.38, 0.34], [0.34, 0.31, 0.28]]);

/// An explosive's fume: pale grey-brown.
pub const FUME: Palette = Palette(&[[0.7, 0.66, 0.58], [0.6, 0.56, 0.5], [0.5, 0.47, 0.43]]);

/// Steam and condensation: white to pale grey.
pub const STEAM: Palette = Palette(&[[0.97, 0.97, 0.99], [0.88, 0.88, 0.9], [0.78, 0.78, 0.8]]);

/// Opacity in quarters, dithered block by block (rule 8): `g` the block's
/// own roll, -0.5 to 0.5 (`grain`). On average as opaque as `a`; as `a`
/// falls, the blocks go down a quarter one by one, in their own order.
pub fn alpha_dither(a: f32, g: f64) -> f32 {
    ((a.clamp(0.0, 1.0) * 4.0 + g as f32).round() / 4.0).clamp(0.0, 1.0)
}

/// How far in and not yet out something is (0 to 1, eased both ends) at
/// `t` s into a life of `life` s, coming in over `fade_in` s and going out
/// over the last `fade_out` s (rule 8).
pub fn envelope(t: f64, life: f64, fade_in: f64, fade_out: f64) -> f64 {
    let ease = |x: f64| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let i = if fade_in > 0.0 { ease(t / fade_in) } else { 1.0 };
    let o = if fade_out > 0.0 { ease((life - t) / fade_out) } else { 1.0 };
    i * o
}


/// The ground's cells as drawn: a metre, or a pixel's worth of whole
/// metres zoomed out (rule 7).
pub fn grid_m(v: &View) -> f64 {
    v.mpp.ceil().max(1.0)
}

/// The block size for something reaching `reach` m round `c` (rule 7): the
/// ground's cells as drawn, or a whole number of them, as few as keeps the
/// part on screen to at most about `most` blocks.
pub fn block_m(v: &View, c: (f64, f64), reach: f64, most: f64) -> f64 {
    let grid = grid_m(v);
    let (l, b, r, t) = v.bounds();
    let w = ((c.0 + reach).min(r) - (c.0 - reach).max(l)).max(0.0);
    let h = ((c.1 + reach).min(t) - (c.1 - reach).max(b)).max(0.0);
    // (Something round fills about three quarters of its square.)
    let want = (0.75 * w * h / most.max(1.0)).sqrt();
    (want / grid).ceil().max(1.0) * grid
}

/// The block size for `n` puffs about `s` m across (see `puff`): the
/// ground's cells as drawn, or as few of them as keeps them all to at most
/// about `most` blocks, and never more than a puff across.
pub fn fine_m(v: &View, n: f64, s: f64, most: f64) -> f64 {
    let grid = grid_m(v);
    let want = s * (n.max(1.0) / most.max(1.0)).sqrt();
    ((want / grid).ceil().max(1.0) * grid).min((s / grid).round().max(1.0) * grid)
}

/// Where a fading thing thins first, and where its colour steps darker or
/// lighter, -0.5 to 0.5 (rules 7, 8): in patches a few blocks across, the
/// way smoke breaks up, with a touch of each block's own roll in it. (Each block's own roll alone, a fading cloud's
/// big blocks stepped down one by one, and a step darker or lighter one by
/// one where its colour changes: polka dots, Benjamin, 3 Dec.)
pub fn patch(seed: u64, i: i64, j: i64) -> f64 {
    let (x, y) = (i as f64 / 5.0, j as f64 / 5.0);
    let n = 0.65 * value(seed, x, y) + 0.35 * value(seed ^ 0x9A7C, x * 2.7 + 3.1, y * 2.7);
    ((n - 0.5) * 2.2 + 0.08 * grain(seed, i, j)).clamp(-0.5, 0.4999)
}

/// A block's own roll of the dice, -0.5 to 0.5 (its dither: rule 7).
#[inline]
pub fn grain(seed: u64, i: i64, j: i64) -> f64 {
    crate::rnd::unit(seed ^ 0xD17E, ((i as u64) << 32) ^ (j as u64 & 0xFFFF_FFFF)) - 0.5
}

/// Paints rows `j0..j1` of `m`-metre blocks on the world's grid on all the
/// drawing threads: `span(j)` gives the stretches of row `j` (first and
/// last block) worth looking at, `cell(i, j)` each block's colour (sRGB
/// and alpha), or None. Blocks of one colour side by side go to rects.rs
/// as one rectangle.
pub fn paint_rows(v: &View, m: f64, j0: i64, j1: i64, span: impl Fn(i64) -> [(i64, i64); 2] + Sync, cell: impl Fn(i64, i64) -> Option<[f32; 4]> + Sync) {
    paint_rows_layer(v, m, j0, j1, span, cell, false);
}

/// `paint_rows`, over everything or (`under`) under the rock in the air
/// (see rects.rs).
pub fn paint_rows_layer(v: &View, m: f64, j0: i64, j1: i64, span: impl Fn(i64) -> [(i64, i64); 2] + Sync, cell: impl Fn(i64, i64) -> Option<[f32; 4]> + Sync, under: bool) {
    paint_rows_to(v, m, j0, j1, span, cell, if under { 1 } else { 0 });
}

/// `paint_rows` to a layer: 0 over everything, 1 under the rock in the air,
/// 2 a blast's gas.
fn paint_rows_to(v: &View, m: f64, j0: i64, j1: i64, span: impl Fn(i64) -> [(i64, i64); 2] + Sync, cell: impl Fn(i64, i64) -> Option<[f32; 4]> + Sync, layer: u8) {
    type Run = Option<(i64, i64, [f32; 4], [u8; 4])>;
    let row = |j: i64, out: &mut Vec<[u32; 4]>| {
        let flush = |run: &mut Run, out: &mut Vec<[u32; 4]>| {
            if let Some((i0, i1, c, _)) = run.take() {
                out.push(crate::paint::run_rec(v, i0, i1, j, m, c));
            }
        };
        for (a, b) in span(j) {
            let mut run: Run = None;
            for i in a..=b {
                let Some(c) = cell(i, j).filter(|c| c[3] > 0.004) else {
                    flush(&mut run, out);
                    continue;
                };
                let key = [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, (c[3] * 255.0) as u8];
                match &mut run {
                    Some(r) if r.1 + 1 == i && r.3 == key => r.1 = i,
                    _ => {
                        flush(&mut run, out);
                        run = Some((i, i, c, key));
                    }
                }
            }
            flush(&mut run, out);
        }
    };
    if j1 <= j0 {
        return;
    }
    let rows: Vec<i64> = (j0..j1).collect();
    let out: Vec<[u32; 4]> = crate::sim::draw_pool().install(|| {
        rows.par_chunks(4)
            .flat_map_iter(|js| {
                let mut o = Vec::new();
                for &j in js {
                    row(j, &mut o);
                }
                o
            })
            .collect()
    });
    match layer {
        1 => crate::rects::put_all_under(out),
        2 => crate::rects::put_all_gas(out),
        _ => crate::rects::put_all(out),
    }
}

/// A wave of material rolling out along the ground with a shock (an air
/// blast's front, a crater's base surge): its front a tall wall of dust
/// leaning forward as it rolls, churning; behind it
/// a body of dust lifted off the ground, back to where it started, thinning
/// as it is left behind. (Until 3 Dec an air blast's front was 40 squares a
/// few metres tall, and a base surge seven puffs a side with nothing
/// between them and the crater: "very muted", "calm at the point of
/// ejection": Benjamin.)
pub struct Wall<'a> {
    /// The direction of its middle from the body's centre (radians), and
    /// the ground's distance from the centre there (m).
    pub a0: f64,
    pub r0: f64,
    /// Along the ground from its middle (m): where its body starts, and how
    /// far its front has got, either way.
    pub from: f64,
    pub front: f64,
    /// How tall it is (m), how far behind it its body stays thick (m) and
    /// how tall that is (a share of the front), and how far behind it any
    /// is left at all (m).
    pub high: f64,
    pub trail: f64,
    pub body: f64,
    pub fade: f64,
    /// Its colour (where on `pal` it starts), how opaque at most, how far
    /// broken up into holes (0 to 1).
    pub pal: &'a Palette,
    pub q0: f64,
    pub alpha: f32,
    pub holes: f64,
    /// Its roll of the dice, and its own clock (s since it set out).
    pub seed: u64,
    pub t: f64,
}

/// Each value's most (`max`) or least over the `k` either side of it (a
/// sliding window, kept in order in a queue: as quick for any `k`).
fn slide(v: &[f64], k: usize, max: bool) -> Vec<f64> {
    let n = v.len();
    let mut out = vec![0.0; n];
    let mut q: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
    let better = |a: f64, b: f64| if max { a >= b } else { a <= b };
    let mut next = 0;
    for (i, o) in out.iter_mut().enumerate() {
        while next < n && next <= i + k {
            while q.back().is_some_and(|&b| better(v[next], v[b])) {
                q.pop_back();
            }
            q.push_back(next);
            next += 1;
        }
        while q.front().is_some_and(|&f| f + k < i) {
            q.pop_front();
        }
        *o = v[*q.front().unwrap()];
    }
    out
}

/// A blast's inferno this frame: where (m), how far it reaches (m), how hot
/// (0 to 1) and how smoky (0 to 1). Rock in the air in it glows and darkens
/// with it (air.rs), so the dome's broken rock is in the fire, not over it.
#[derive(Clone, Copy, Debug)]
pub struct Inferno {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub heat: f32,
    pub smoke: f32,
}

static INFERNOS: std::sync::Mutex<Vec<(u64, Inferno)>> = std::sync::Mutex::new(Vec::new());
static FRAME: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A blast's inferno, for this frame.
pub fn inferno(f: Inferno) {
    let n = FRAME.load(std::sync::atomic::Ordering::Relaxed);
    let mut v = INFERNOS.lock().unwrap_or_else(|e| e.into_inner());
    v.retain(|(k, _)| *k + 2 >= n);
    if v.len() < 64 {
        v.push((n, f));
    }
}

/// A new frame: infernos older than a couple of frames forgotten.
pub fn next_frame() {
    FRAME.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// The infernos of the last couple of frames.
pub fn infernos() -> Vec<Inferno> {
    let n = FRAME.load(std::sync::atomic::Ordering::Relaxed);
    let mut v = INFERNOS.lock().unwrap_or_else(|e| e.into_inner());
    v.retain(|(k, _)| *k + 2 >= n);
    // (The latest of each place.)
    let mut out: Vec<Inferno> = Vec::new();
    for (_, f) in v.iter().rev() {
        if !out.iter().any(|o| (o.x - f.x).abs() < 1.0 && (o.y - f.y).abs() < 1.0) {
            out.push(*f);
        }
    }
    out
}

/// The most `fine_at`'s churn adds (its octaves' amplitudes, halved).
const FINE_MAX: f64 = 0.5 * (0.5 + 0.31 + 0.193 + 0.12 + 0.074);

/// Paints a wave (see `Wall`) on all the drawing threads, cell by cell on
/// the world's grid (rule 7; in columns along the curved ground, cells were
/// missed in curved seams), cut off by the ground.
pub fn wall(v: &View, gr: &crate::paint::Ground, w: &Wall) {
    if w.alpha <= 0.004 || w.front <= w.from || w.high <= 0.0 {
        return;
    }
    // Each side its own (never a mirror image: Benjamin, 3 Dec): how tall,
    // how far it has got, its churn, from its roll of the dice.
    let side_k = |sg: f64| {
        let s = if sg > 0.0 { 1 } else { 2 };
        let uu = |k: u64| crate::rnd::unit(w.seed ^ 0x51DE_5, s * 16 + k);
        (0.7 + 0.6 * uu(0), 0.86 + 0.2 * uu(1), w.seed ^ (s * 0x9E37_79B9))
    };
    let (kl, kr) = (side_k(-1.0), side_k(1.0));
    let (l, b, r, t) = v.bounds();
    let hmax = w.high * kl.0.max(kr.0) * 1.7;
    let reach = w.front * kl.1.max(kr.1) + 0.4 * hmax;
    let mid = (w.a0.cos() * w.r0, w.a0.sin() * w.r0);
    let span = reach + hmax;
    let (x0, x1) = ((mid.0 - span).max(l), (mid.0 + span).min(r));
    let (y0, y1) = ((mid.1 - span).max(b), (mid.1 + span).min(t));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    // Blocks of the world's own cells, as few as keep it to about 150,000
    // over half the screen (rule 7): by the zoom alone, the same all its
    // life. (By how far it had got, its blocks went a size up all at once
    // as it grew: blinking, Benjamin, 4 Dec.)
    let (vl, vb, vr, vt) = v.bounds();
    let area = 0.5 * (vr - vl) * (vt - vb);
    let grid = grid_m(v);
    let m = ((area / 150_000.0).sqrt() / grid).ceil().max(1.0) * grid;
    let sc = 1.0 / (0.3 * w.high).max(2.0 * m);
    let oct = (((1.0 / sc) / (2.3 * 3.0 * m)).max(1.0).ln() / 2.3f64.ln()).ceil().min(5.0) as u32;
    let fine_at = |seed: u64, x: f64, y: f64| {
        let (mut s, mut f, mut amp) = (0.0, 2.3, 0.5);
        for o in 0..oct {
            s += amp * (value(seed ^ (0xA110 + o as u64), x * f + 1.7 * o as f64, y * f) - 0.5);
            f *= 2.3;
            amp *= 0.62;
        }
        s
    };
    // The ground's top along it, column by column, as the world's cells
    // have it (crater, rim, rubble and all): it rolls over that. (By the
    // ground's height round the body, the highest ground in each of a few
    // thousand directions, it floated over hollows and craters and ran
    // through mounds: "don't conform to the terrain", Benjamin, 4 Dec.)
    let col_m = m.max(1.0);
    // (On a fixed grid along the ground, whole blocks from its middle:
    // laid out from its front, which moves every frame, the columns slid
    // and its foot flickered.)
    let k0 = (-span / col_m).floor() as i64 - 1;
    let x_lo = k0 as f64 * col_m;
    let cols = ((2.0 * span) / col_m).ceil() as usize + 3;
    use rayon::prelude::*;
    let tops: Vec<f64> = crate::sim::draw_pool().install(|| (0..cols)
        .into_par_iter()
        .map(|k| {
            let xs = x_lo + k as f64 * col_m;
            let a = w.a0 + xs / w.r0;
            let (ux, uy) = (a.cos(), a.sin());
            let g0 = (gr.at)(a).unwrap_or(w.r0);
            // (Only where it can be seen.)
            let p = (ux * g0, uy * g0);
            if p.0 < l - hmax || p.0 > r + hmax || p.1 < b - hmax || p.1 > t + hmax {
                return g0;
            }
            let open_at = |r: f64| (gr.open)((ux * r).floor() as i64, (uy * r).floor() as i64);
            // The top of the ground there, in whole steps of a block from a
            // fixed grid of heights (so the same ground gives the same top
            // every frame, whatever the height said: from where the height
            // put it, the wave's foot jittered a block up and down frame to
            // frame), found by steps doubling then halving, about twenty
            // looks a column. (A cell at a time, a big crater's surge
            // looked hundreds of cells down each of thousands of columns
            // every frame.)
            let base = (g0 / col_m).round() as i64;
            let solid_k = |k: i64| !open_at((k as f64 + 0.5) * col_m);
            // The lowest open block over solid ground: from `base`, down
            // while open, or up while solid.
            let top = if !solid_k(base - 1) {
                let limit = 400i64;
                let mut s = 1i64;
                while s < limit && !solid_k(base - 1 - s) {
                    s *= 2;
                }
                // (`base - 1 - near` open, `base - 1 - far` solid.)
                let (mut near, mut far) = (s / 2, s.min(limit));
                while far - near > 1 {
                    let mid = (near + far) / 2;
                    if solid_k(base - 1 - mid) {
                        far = mid;
                    } else {
                        near = mid;
                    }
                }
                base - 1 - near
            } else {
                let limit = 100i64;
                let mut s = 1i64;
                while s < limit && solid_k(base - 1 + s) {
                    s *= 2;
                }
                // (`base - 1 + near` solid, `base - 1 + far` open.)
                let (mut near, mut far) = (s / 2, s.min(limit));
                while far - near > 1 {
                    let mid = (near + far) / 2;
                    if solid_k(base - 1 + mid) {
                        near = mid;
                    } else {
                        far = mid;
                    }
                }
                base - 1 + far
            };
            top as f64 * col_m
        })
        .collect());
    // (Smoothed over a share of its height: on each lump of rubble cell by
    // cell, its top stood in spikes.)
    let raw = tops;
    // (Over hollows narrower than about half its reach as though filled,
    // its crater's own gas filling its crater: following the ground down
    // into it, a strike's surge was a V of dust down its walls. Broad
    // ground it follows.)
    let closed = {
        // (At most about half its height: by a share of its reach, an air
        // blast's wave kilometres out took whole valleys for hollows,
        // floated over them and lost its body to its billowing underside.)
        let k = ((0.25 * w.front.max(w.high)).min(0.5 * w.high) / col_m).round().max(1.0) as usize;
        slide(&slide(&raw, k, true), k, false)
    };
    let tops = {
        let k = ((0.25 * w.high) / col_m).round().max(1.0) as usize;
        let mut sum = vec![0.0; cols + 1];
        for (i, g) in closed.iter().enumerate() {
            sum[i + 1] = sum[i] + g;
        }
        (0..cols).map(|i| {
            let (a, z) = (i.saturating_sub(k), (i + k + 1).min(cols));
            (sum[z] - sum[a]) / (z - a) as f64
        }).collect::<Vec<f64>>()
    };
    let top_at = |xs: f64| {
        let f = ((xs - x_lo) / col_m).clamp(0.0, (cols - 1) as f64);
        tops[f.round() as usize]
    };
    // Its billows' tops along it, column by column (the same all the way
    // up a column: worked out once a column, not once a cell).
    let lobes: Vec<f64> = (0..cols)
        .map(|k| {
            let xs = x_lo + k as f64 * col_m;
            value(w.seed ^ 0x10BE, xs / (0.5 * w.high).max(m), w.t * 0.15) + 0.5 * value(w.seed ^ 0x10BF, xs / (0.18 * w.high).max(m), w.t * 0.3)
        })
        .collect();
    let lobe_at = |xs: f64| {
        let f = ((xs - x_lo) / col_m).clamp(0.0, (cols - 1) as f64);
        let i = (f.floor() as usize).min(cols - 2);
        let k = f - i as f64;
        lobes[i] * (1.0 - k) + lobes[i + 1] * k
    };
    // (The ground's own top in each column, unsmoothed: never painted into
    // it.)
    let raw_at = |xs: f64| {
        let f = ((xs - x_lo) / col_m).clamp(0.0, (cols - 1) as f64);
        raw[f.round() as usize]
    };
    let cell = |i: i64, j: i64| -> Option<[f32; 4]> {
        let (px, py) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
        let rr = px.hypot(py);
        let mut da = py.atan2(px) - w.a0;
        if da > std::f64::consts::PI {
            da -= std::f64::consts::TAU;
        } else if da < -std::f64::consts::PI {
            da += std::f64::consts::TAU;
        }
        let g = top_at(da * w.r0);
        let z = rr - g;
        let ground = raw_at(da * w.r0);
        if z < 0.0 || z > hmax || rr < ground {
            return None;
        }
        // Over a hollow it rolls over (a crater, full of its gas): its
        // underside in billows, so what fills the hollow shows up into it
        // (flat along where the ground lay, it stood on the crater's gas as
        // a lid).
        let hollow = (g - ground).min(0.35 * w.high);
        if hollow > m && z < hollow * value(w.seed ^ 0x40B1, da * w.r0 / (0.15 * w.high).max(m), w.t * 0.3) {
            return None;
        }
        // Along the ground from its middle, either way (+ one side, - the
        // other), and how far over to the + side's own numbers: blended
        // over a wide stretch across the middle, one piece of churn right
        // across it (each side drawn from its own, there was a line down
        // the middle: Benjamin, 3 Dec).
        let xs = da * w.r0;
        let x = xs.abs();
        let blend = (0.35 * w.front).max(w.high);
        let f = {
            let s = (0.5 + 0.5 * xs / blend).clamp(0.0, 1.0);
            s * s * (3.0 - 2.0 * s)
        };
        let (kh, kf) = (kl.0 + (kr.0 - kl.0) * f, kl.1 + (kr.1 - kl.1) * f);
        let seed = w.seed;
        let front = w.from + (w.front - w.from) * kf;
        let high = w.high * kh;
        // (Its front's face ragged all the way up: cut at one place, it
        // stood as a flat-faced slab: 3 Dec.)
        let face = 0.3 * high * (value(seed ^ 0xFACE, z / (0.12 * high).max(m), x / (0.4 * high).max(m) + w.t * 0.4) - 0.5);
        let behind = front - x + face;
        if x < w.from || behind > w.fade || behind < -0.45 * high {
            return None;
        }
        // Fading in, dithered, from where its body starts (a fireball's
        // edge: cut there, it stood in a straight line).
        let fade_in = (x - w.from) / (0.25 * high).max(m);
        if fade_in < 1.0 && fade_in < patch(seed ^ 0xF00D, i, j) + 0.5 {
            return None;
        }
        // How tall here: tallest at the front, its body lower behind; its
        // top in billows of every size (lobes half its height across).
        let hb = high * (w.body + (1.0 - w.body) * (-behind.max(0.0) / w.trail.max(1.0)).exp());
        let lobe = lobe_at(xs);
        // (Over its highest top here, whatever its churn: done.)
        if z > hb * (0.45 + 0.55 * lobe + 0.3 * FINE_MAX) {
            return None;
        }
        let left = (behind / w.fade.max(1.0)).clamp(0.0, 1.0);
        // The material rolls: its pattern lags the front (moving out either
        // way at 0.6 of its pace, smoothly across the middle) and rises
        // through it.
        let u = (xs - 0.6 * front * (xs / blend).tanh()) * sc;
        let vz = z * sc - w.t * 0.5;
        let n = value(seed, u, vz);
        let n2 = value(seed ^ 0x2A11, u * 2.3 + 5.0, vz * 2.3);
        let fine = fine_at(seed, u, vz);
        let top = hb * (0.45 + 0.55 * lobe + 0.3 * fine);
        if z > top {
            return None;
        }
        let zf = z / top.max(1e-6);
        // Its nose bulging forward at mid height as it rolls over.
        if behind < 0.0 {
            let bulge = 0.4 * high * (std::f64::consts::PI * (z / hb.max(1e-6)).min(1.0)).sin().max(0.0) * (0.5 + 0.7 * n2 + fine);
            if -behind > bulge {
                return None;
            }
        }
        // Holes as it thins, from behind and from the top.
        let hole = w.holes + 0.9 * left + 0.3 * (zf - 0.7).max(0.0);
        if n2 + 0.6 * fine < hole * 0.8 {
            return None;
        }
        // Lit from above, in its own shadow at its foot and under each
        // billow, dithered (rules 3, 6, 7): strong steps, a mass, not a
        // flat band.
        let step = if zf > 0.82 { -0.22 } else if zf > 0.6 { -0.1 } else if zf < 0.2 { 0.3 } else if zf < 0.4 { 0.14 } else { 0.0 };
        let q = w.q0 + (n - 0.5) * 0.7 + fine * 0.5 + 0.14 * patch(seed, i, j) + step + 0.25 * left;
        let col = w.pal.at(q);
        // (Thinning to nothing as it is left behind: held at 40%, it
        // ended in a cut.)
        let a = alpha_dither(w.alpha * (1.0 - left * left) as f32 * if zf > 0.92 { 0.75 } else { 1.0 }, patch(seed ^ 0xA1FA, i, j));
        Some([col[0], col[1], col[2], a])
    };
    let (i0, i1) = ((x0 / m).floor() as i64, (x1 / m).ceil() as i64);
    paint_rows(v, m, (y0 / m).floor() as i64, (y1 / m).ceil() as i64, |_| [(i0, i1), (0, -1)], cell);
    // (No painted rock flung off its front: the simulation throws the
    // ground it tears up, drawn as it flies. Painted too, at hundreds a
    // side of one size and a few dark colours, it showed as polka dots
    // over the smoke: Benjamin, 3 Dec.)
}

/// A puff of dust, smoke, fire or steam `s` m across at `p`, in blocks `m`
/// m on the world's grid (rules 1, 6 and 7; `fine_m`): ragged, a step
/// lighter on top (`up`) and darker under, its colour `q` down `pal`
/// dithered a step either way, `a` opaque, cut off by the ground. (Each
/// puff was one block as big as itself.)
#[allow(clippy::too_many_arguments)]
pub fn puff(v: &View, p: (f64, f64), s: f64, m: f64, up: (f64, f64), pal: &Palette, q: f64, a: f32, seed: u64, under: &dyn Fn(f64, f64) -> bool) {
    if a <= 0.004 {
        return;
    }
    let r = 0.5 * s;
    if r <= 0.75 * m {
        if !under(p.0, p.1) {
            let c = pal.at(q);
            crate::paint::cell_block_over(v, p.0, p.1, m, [c[0], c[1], c[2], alpha_dither(a, patch(seed ^ 0xA1FA, 0, 0))]);
        }
        return;
    }
    let (ic, jc) = ((p.0 / m).floor() as i64, (p.1 / m).floor() as i64);
    let k = (r / m).ceil() as i64;
    for dj in -k..=k {
        for di in -k..=k {
            let (x, y) = (((ic + di) as f64 + 0.5) * m, ((jc + dj) as f64 + 0.5) * m);
            let (dx, dy) = (x - p.0, y - p.1);
            // (Its own pattern, moving with it.)
            let g = grain(seed, di, dj);
            let d = (dx * dx + dy * dy).sqrt() / r;
            if d > 0.85 + 0.35 * g || under(x, y) {
                continue;
            }
            let lift = (dx * up.0 + dy * up.1) / r;
            let step = if lift > 0.35 { -0.12 } else if lift < -0.35 { 0.12 } else { 0.0 };
            let c = pal.at(q + step + 0.16 * patch(seed ^ 0x9E, di, dj));
            let al = alpha_dither(a * if d > 0.7 { 0.75 } else { 1.0 }, patch(seed ^ 0xA1FA, di, dj));
            crate::paint::cell_block_over(v, x, y, m, [c[0], c[1], c[2], al]);
        }
    }
}

/// A cloud of fire or plasma (a fireball, an antimatter core, the gas out
/// of a vent): rules 1 to 5 in one painter.
pub struct Cloud<'a> {
    /// Its middle (m), and up (a unit vector, away from the body).
    pub c: (f64, f64),
    pub up: (f64, f64),
    /// How far it reaches across (m); how much taller than wide over its
    /// middle (1 round), and under it.
    pub r: f64,
    pub tall: f64,
    pub low: f64,
    /// How far it has cooled (0 white-hot through, 1 smoke).
    pub heat: f64,
    pub pal: &'a Palette,
    /// Where on the palette its heart starts (a conventional charge's
    /// fire is never white).
    pub base: f64,
    /// How ragged its edge, and how far it has broken up into holes (0 to
    /// 1), and how opaque at most.
    pub rag: f64,
    pub holes: f64,
    pub alpha: f32,
    /// Its roll of the dice, the game's clock (for the churn), and at most
    /// how many blocks.
    pub seed: u64,
    pub t: f64,
    pub blocks: f64,
    /// The most it reaches over its life (m), which sets its blocks' size,
    /// and its radius at full size, which sets its churn's: the same all
    /// its life. (Set by how big it was that frame, its blocks went a size
    /// up all at once as it grew, and its pattern zoomed about its middle:
    /// "blinking", "sprites that rotate by small amounts", Benjamin, 4 Dec.)
    pub grain_r: f64,
    pub churn_r: f64,
}

/// Paints a cloud (cut off by the ground: `under`), on all the drawing
/// threads, a row of blocks at a time.
pub fn cloud(pos: &mut Pos, col: &mut Col, v: &View, k: &Cloud, under: &(dyn Fn(f64, f64) -> bool + Sync)) {
    let _ = (pos, col);
    if k.r <= 0.0 || k.alpha <= 0.0 {
        return;
    }
    let side = (-k.up.1, k.up.0);
    let reach = k.r * k.tall.max(k.low).max(1.0) * 1.35;
    let m = block_m(v, k.c, k.grain_r.max(reach), k.blocks);
    let (l, b, r, t) = v.bounds();
    let (x0, x1) = (((k.c.0 - reach).max(l - m) / m).floor() as i64, ((k.c.0 + reach).min(r + m) / m).ceil() as i64);
    let (y0, y1) = (((k.c.1 - reach).max(b - m) / m).floor() as i64, ((k.c.1 + reach).min(t + m) / m).ceil() as i64);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    // The churn: the noise drifting up through it, slowly (rule 4).
    let drift = k.t * 0.12;
    let sc = 1.0 / (k.churn_r * 0.24).max(1.0);
    // Finer turns of it, each 2.3 times smaller, down to about three
    // blocks across (rule 7).
    let oct = (((1.0 / sc) / (2.3 * 2.3 * 3.0 * m)).max(1.0).ln() / 2.3f64.ln()).ceil().min(6.0) as u32;
    let cell = |i: i64, j: i64| -> Option<[f32; 4]> {
        {
            let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
            let (dx, dy) = (x - k.c.0, y - k.c.1);
            let h = dx * k.up.0 + dy * k.up.1;
            let s = dx * side.0 + dy * side.1;
            let hs = h / (k.r * if h > 0.0 { k.tall } else { k.low }).max(1e-6);
            let ss = s / k.r;
            let d = (hs * hs + ss * ss).sqrt();
            if d > 1.4 {
                return None;
            }
            // (In the cloud's own frame, so its pattern rises with it.)
            let (nx, ny) = (s * sc, h * sc - drift);
            let n = value(k.seed, nx, ny);
            let n2 = value(k.seed ^ 0x51DE, nx * 2.3 + 7.0, ny * 2.3);
            let mut fine = 0.0;
            let (mut f, mut amp) = (2.3 * 2.3, 0.5);
            for o in 0..oct {
                fine += amp * (value(k.seed ^ (0xF1E0 + o as u64), nx * f + 3.7 * o as f64, ny * f) - 0.5);
                f *= 2.3;
                amp *= 0.62;
            }
            // Its edge, ragged at every size.
            let edge = 1.0 + k.rag * (n - 0.5) * 0.9 + k.rag * (n2 - 0.5) * 0.35 + k.rag * fine * 0.55;
            // Holes as it breaks up, from the edge in (rule 5).
            if d > edge || (k.holes > 0.0 && n2 + 0.6 * fine < k.holes * (0.35 + 0.9 * d)) || under(x, y) {
                return None;
            }
            // How hot this block is: hottest at the heart; cooling with the
            // cloud, and toward its edge; lumpy, and dithered (rules 3, 7).
            let g = patch(k.seed, i, j);
            // (Its heat and place in it no further than just short of the
            // palette's end, so the churn still shows once cooled to smoke:
            // past it every block was its last colour, a 1 Gt cloud's smoke
            // one flat grey.)
            let hot = (k.heat * 0.85 + d * (0.25 + 0.35 * k.heat)).min(0.9);
            let q = k.base + (1.0 - k.base) * (hot + (n - 0.5) * 0.4 + (n2 - 0.5) * 0.25 + fine * 0.35 + g * 0.1);
            let c = k.pal.at(q);
            // Lit from above (rule 6): its top a step lighter, its
            // underside a step or two darker, the more so once it has
            // cooled (fire lights itself). In steps, lumpy at the edges.
            let hn = hs + (n2 - 0.5) * 0.3 + fine * 0.25;
            let step = if hn > 0.45 { 0.22 } else if hn > 0.15 { 0.1 } else if hn < -0.45 { -0.32 } else if hn < -0.1 { -0.16 } else { 0.0 };
            let f = (1.0 + step * (0.3 + 0.7 * k.heat.min(1.0))) as f32;
            let c = [(c[0] * f).min(1.0), (c[1] * f).min(1.0), (c[2] * f).min(1.0)];
            let rim = if d > edge - 0.08 { 0.75 } else { 1.0 };
            let a = alpha_dither(k.alpha * rim, patch(k.seed ^ 0xA1FA, i, j));
            Some([c[0], c[1], c[2], a])
        }
    };
    paint_rows(v, m, y0, y1, |_| [(x0, x1 - 1), (0, -1)], cell);
}

/// A big faint glow (air lit up round a blast): rings of blocks in steps of
/// strength, thinning out at its edge (rule 1: not a soft disc), cut off
/// by the ground. `f(d)` gives the colour and strength at `d` (0 middle, 1
/// edge).
pub fn glow(pos: &mut Pos, col: &mut Col, v: &View, c: (f64, f64), r: f64, seed: u64, under: &dyn Fn(f64, f64) -> bool, f: impl Fn(f64) -> [f32; 4]) {
    if r <= 0.0 {
        return;
    }
    let m = block_m(v, c, r, 60_000.0);
    let (l, b, rr, t) = v.bounds();
    let (x0, x1) = (((c.0 - r).max(l - m) / m).floor() as i64, ((c.0 + r).min(rr + m) / m).ceil() as i64);
    let (y0, y1) = (((c.1 - r).max(b - m) / m).floor() as i64, ((c.1 + r).min(t + m) / m).ceil() as i64);
    for j in y0..y1 {
        for i in x0..x1 {
            let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
            let d = (x - c.0).hypot(y - c.1) / r;
            if d > 1.0 || under(x, y) {
                continue;
            }
            let mut k = f((d + 0.08 * patch(seed, i, j)).clamp(0.0, 1.0));
            // (Its strength in steps; past the middle, thinned out block by
            // block, as dithered as the ground's own looks.)
            k[3] = alpha_dither(k[3] * 1.15, patch(seed ^ 0xA1FA, i, j)) * 0.8;
            let thin = d * d;
            if crate::rnd::unit(seed ^ 0x6100, ((i as u64) << 32) ^ (j as u64 & 0xFFFF_FFFF)) < thin * 0.6 {
                continue;
            }
            cell_block(pos, col, v, x, y, m, k);
        }
    }
}
