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

/// The ion cannon's beam: white, pale blue-white, ice blue, steel blue,
/// deep blue, blue-grey haze. Blue all the way down, never PLASMA's violet
/// (the art critic, 9 Dec).
pub const ION: Palette = Palette(&[
    [1.0, 1.0, 1.0],
    [0.85, 0.93, 1.0],
    [0.6, 0.82, 1.0],
    [0.35, 0.55, 0.85],
    [0.18, 0.28, 0.6],
    [0.32, 0.36, 0.45],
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

/// How thick the body's atmosphere is (m; see `set_atmosphere`), for how high
/// a fireball's cloud can climb (cine.rs).
static ATMOSPHERE_M: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn set_atmosphere(m: f64) {
    ATMOSPHERE_M.store(m.to_bits(), std::sync::atomic::Ordering::Relaxed);
}

pub fn atmosphere() -> f64 {
    f64::from_bits(ATMOSPHERE_M.load(std::sync::atomic::Ordering::Relaxed))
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


/// How much of the light pass's light smoke catches, where it is thick
/// (the ground, solid, takes it all).
const SMOKE_CATCH: f32 = 0.85;
/// The most light smoke takes on in any channel (linear).
const SMOKE_CAP: f32 = 0.32;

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
    let light = crate::fx::LIGHT.lock().unwrap().clone();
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
            // Lit by the one light pass (fx::LightField, in its own bands),
            // as the ground is: a fireball, lava, a beam through it. The
            // thicker the smoke there, the more of the light it catches (art
            // and cinematic critics, 9 Dec: one engine, so smoke and ground
            // agree; the ion cannon's "flashlight through smoke", Benjamin).
            let c = match &light {
                Some(lf) => match Some(lf.at_smooth(x, y)).filter(|l| l[0].max(l[1]).max(l[2]) > 0.004) {
                    Some(l) => {
                        let thick = (((edge - d) * 2.0).clamp(0.0, 1.0) * (0.6 + 0.9 * (n - 0.5) + 0.6 * fine).clamp(0.2, 1.0)) as f32;
                        let lc = bevy::prelude::Color::srgb(c[0], c[1], c[2]).to_linear();
                        let catch = SMOKE_CATCH * thick;
                        // (Each channel's gain capped as one, so the light
                        // keeps its own hue instead of adding up to white:
                        // cinematic critic, round three.)
                        // The light's strength (its brightest channel), in
                        // quarter steps, dithered a step; its colour kept as
                        // the light's own (so ION light stays blue, never
                        // teal from one channel clipping before another:
                        // art critic, round three). Only cooled smoke takes
                        // it: a fireball is its own light (explosion rules
                        // §2.3).
                        let cool = ((k.heat - 0.5) / 0.4).clamp(0.0, 1.0) as f32;
                        let top = l[0].max(l[1]).max(l[2]).max(1e-6);
                        let lev = ((top * catch * cool / SMOKE_CAP * 4.0 + patch(k.seed ^ 0x11E7, i, j) as f32 - 0.5).round().clamp(0.0, 4.0)) / 4.0;
                        let f = lev * SMOKE_CAP / top;
                        let o = bevy::prelude::Color::linear_rgb(lc.red + l[0] * f, lc.green + l[1] * f, lc.blue + l[2] * f).to_srgba();
                        [o.red.clamp(0.0, 1.0), o.green.clamp(0.0, 1.0), o.blue.clamp(0.0, 1.0)]
                    }
                    None => c,
                },
                None => c,
            };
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

/// Which open blocks of a grid (`open`, `gw` x `gh`, row by row) lie in
/// open space at least `min` blocks across both ways (along the row and up
/// the column), the grid's edges taken as open beyond (so open space
/// running off it counts as wide). A crack or a slot between falling
/// columns is narrow one way or the other; a cavity's room, a crater or the
/// sky is wide both ways. (The blast's gas painted into every slot, and its
/// flash lighting them, stood as thin vertical lines of fire and light over
/// a big blast's broken rock: "still there", Benjamin, 7 Dec.)
pub fn wide_open(open: &[bool], gw: usize, gh: usize, min: usize) -> Vec<bool> {
    let mut across = vec![0u32; gw * gh];
    let mut up = vec![0u32; gw * gh];
    let far = min as u32;
    for j in 0..gh {
        let mut i = 0;
        while i < gw {
            if !open[i + j * gw] {
                i += 1;
                continue;
            }
            let s = i;
            while i < gw && open[i + j * gw] {
                i += 1;
            }
            let n = (i - s) as u32 + if s == 0 || i == gw { far } else { 0 };
            for k in s..i {
                across[k + j * gw] = n;
            }
        }
    }
    for i in 0..gw {
        let mut j = 0;
        while j < gh {
            if !open[i + j * gw] {
                j += 1;
                continue;
            }
            let s = j;
            while j < gh && open[i + j * gw] {
                j += 1;
            }
            let n = (j - s) as u32 + if s == 0 || j == gh { far } else { 0 };
            for k in s..j {
                up[i + k * gw] = n;
            }
        }
    }
    (0..gw * gh).map(|k| open[k] && across[k] >= far && up[k] >= far).collect()
}

/// How many blocks of `g` m make the least width of open space that the
/// blast's gas fills and its light reaches into (see `wide_open`): 4 m, at
/// least two blocks.
pub fn wide_min(g: f64) -> usize {
    ((4.0 / g.max(1e-6)).ceil() as usize).max(2)
}

/// Ground falling in place this frame (pour.rs's runs: a column of broken
/// rock dropping into the room under it, lifted out of the world while it
/// falls; or ground already moved, shown falling into place): the cells
/// from where each lay to where it is drawn now, by line. Taken as still
/// there by the blast's gas and light (see `holds`): open in the world
/// while it falls, the room it left drew as tall stripes of fire and light
/// over a big blast's settling rock (Benjamin, 7 Dec).
#[derive(Default)]
pub struct Falling {
    lines: std::collections::HashMap<((i64, i64), i64), Vec<(i64, i64)>>,
    /// Rock in the air in sight, by AIR_BIN-metre square (see `with_air`).
    air: std::collections::HashSet<(i64, i64)>,
}

/// The squares rock in the air is noted in (m).
const AIR_BIN: f64 = 2.0;

impl Falling {
    pub fn new(runs: &[dft_sim::pour::RunDraw]) -> Falling {
        let mut f = Falling::default();
        let mut add = |dn: (i64, i64), a: (i64, i64), b: (i64, i64)| {
            let key = a.0 * dn.1 - a.1 * dn.0;
            let (ta, tb) = (a.0 * dn.0 + a.1 * dn.1, b.0 * dn.0 + b.1 * dn.1);
            f.lines.entry((dn, key)).or_default().push((ta.min(tb), ta.max(tb)));
        };
        for r in runs {
            let dn = (r.dn.0, r.dn.1);
            if dn == (0, 0) || r.cells.is_empty() {
                continue;
            }
            let off = r.off.max(r.prev).ceil() as i64;
            if r.settle {
                // Each where it lies now, drawn `off` back up the way.
                for &(c, _) in r.cells.iter() {
                    add(dn, (c.0, c.1), (c.0 - dn.0 * off, c.1 - dn.1 * off));
                }
            } else {
                // From the top of where it lay to the bottom of where it is.
                let top = r.cells[r.cells.len() - 1].0;
                let low = (r.base.0 + dn.0 * off, r.base.1 + dn.1 * off);
                add(dn, (top.0, top.1), low);
            }
        }
        f
    }

    /// And rock in the air within `bounds` (l, b, r, t): a blast's dome
    /// rising in pieces, its ground flying. The room between and behind
    /// its pieces is open in the world, but drawn over by them: the gas
    /// painted there behind the gaps between the pieces stood as stripes of
    /// fire down through the rising dome, and its light as pale lines.
    pub fn with_air(mut self, cells: &[dft_sim::bodies::AirCell], bounds: (f64, f64, f64, f64)) -> Falling {
        let (l, b, r, t) = bounds;
        for a in cells {
            if a.x < l || a.x > r || a.y < b || a.y > t {
                continue;
            }
            let h = 0.5 * a.size.max(1) as f64;
            let (i0, i1) = (((a.x - h) / AIR_BIN).floor() as i64, ((a.x + h) / AIR_BIN).floor() as i64);
            let (j0, j1) = (((a.y - h) / AIR_BIN).floor() as i64, ((a.y + h) / AIR_BIN).floor() as i64);
            for i in i0..=i1 {
                for j in j0..=j1 {
                    self.air.insert((i, j));
                }
            }
        }
        self
    }

    /// Whether cell (x, y) is ground falling in place, or under rock in
    /// the air.
    pub fn holds(&self, x: i64, y: i64) -> bool {
        if !self.air.is_empty() && self.air.contains(&(((x as f64 + 0.5) / AIR_BIN).floor() as i64, ((y as f64 + 0.5) / AIR_BIN).floor() as i64)) {
            return true;
        }
        self.holds_ground(x, y)
    }

    /// Whether cell (x, y) is ground falling in place (not rock in the air).
    pub fn holds_ground(&self, x: i64, y: i64) -> bool {
        if self.lines.is_empty() {
            return false;
        }
        [(0, -1), (0, 1), (-1, 0), (1, 0), (1, -1), (-1, -1), (1, 1), (-1, 1)].iter().any(|&dn: &(i64, i64)| {
            let key = x * dn.1 - y * dn.0;
            let t = x * dn.0 + y * dn.1;
            self.lines.get(&(dn, key)).is_some_and(|v| v.iter().any(|&(a, b)| t >= a && t <= b))
        })
    }
}

/// One puff of a field's smoke this frame (see `field`): its middle, reach,
/// how flat-bottomed (its reach under it, as a share), how far cooled (0
/// white-hot .. over 1 smoke), how broken up, how opaque, its dice.
pub struct FieldPuff {
    pub c: (f64, f64),
    pub rr: f64,
    pub low: f64,
    pub heat: f32,
    pub holes: f32,
    pub alpha: f32,
    pub seed: u64,
}

/// A beam lighting the smoke of a field from inside it (the ion cannon's:
/// Benjamin, 9 Dec, "a flashlight through smoke"): where it enters the
/// ground and its way down, its width (m) and strength (0..2).
#[derive(Clone, Copy)]
pub struct Shaft {
    pub entry: (f64, f64),
    pub way: (f64, f64),
    pub w: f64,
    pub k: f64,
}

/// A field's density grid, as painted (for what lights or strikes in it).
pub struct Field {
    pub m: f64,
    i0: i64,
    j0: i64,
    nx: usize,
    ny: usize,
    dens: Vec<f32>,
}

impl Field {
    /// How thick the smoke is at `p` (0 none; about 0.3 its edge).
    pub fn at(&self, p: (f64, f64)) -> f32 {
        let (i, j) = ((p.0 / self.m).floor() as i64 - self.i0, (p.1 / self.m).floor() as i64 - self.j0);
        if i < 0 || j < 0 || i >= self.nx as i64 || j >= self.ny as i64 {
            return 0.0;
        }
        self.dens[j as usize * self.nx + i as usize]
    }
}

/// The density a field's cells must reach to be drawn.
const FIELD_EDGE: f32 = 0.38;

/// Paints many puffs of smoke as one body (the art critic's challenge, 9
/// Dec: hundreds of separate clouds, each with its own holes, averaged into
/// static): their churned densities added into one grid at the ground's
/// grain (coarser only past 600,000 cells), then each cell over the edge
/// stepped in opacity by how thick it is (its edge torn by fine churn, not
/// an even rim), coloured by its heat (FIRE cooling to DUST), lit from
/// above, catching the one light pass where thick and cooled, and lit by
/// the beams through it (`Shaft`): each cell by how near the beam and how
/// little smoke lies between, so thick clumps throw shadows outward, the
/// light reaching further for a wider beam (art and cinematic critics'
/// challenge, 9 Dec).
#[allow(clippy::too_many_arguments)]
pub fn field(v: &View, parts: &[FieldPuff], up: (f64, f64), grid: f64, now: f64, under: &(dyn Fn(f64, f64) -> bool + Sync), shafts: &[Shaft]) -> Option<Field> {
    if parts.is_empty() {
        return None;
    }
    let (l, b, r, t) = v.bounds();
    let mut bb = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in parts {
        let e = 1.4 * p.rr;
        bb = (bb.0.min(p.c.0 - e), bb.1.min(p.c.1 - e), bb.2.max(p.c.0 + e), bb.3.max(p.c.1 + e));
    }
    let bb = (bb.0.max(l), bb.1.max(b), bb.2.min(r), bb.3.min(t));
    if bb.2 <= bb.0 || bb.3 <= bb.1 {
        return None;
    }
    let g0 = grid.max(1.0);
    let mut m = g0;
    let cells = (bb.2 - bb.0) * (bb.3 - bb.1) / (m * m);
    if cells > 600_000.0 {
        m = ((m * (cells / 600_000.0).sqrt()) / g0).ceil() * g0;
    }
    let (i0, j0) = ((bb.0 / m).floor() as i64, (bb.1 / m).floor() as i64);
    let (nx, ny) = (((bb.2 / m).ceil() as i64 - i0 + 1) as usize, ((bb.3 / m).ceil() as i64 - j0 + 1) as usize);
    let mut dens = vec![0.0f32; nx * ny];
    let mut heat = vec![0.0f32; nx * ny];
    // (Its mottling, sampled in each puff's own frame and carried with it,
    // not laid over the plume in the world's: art critic, round six.)
    let mut tex = vec![0.0f32; nx * ny];
    let side = (-up.1, up.0);
    // (The churn: drifting up, and rolling, each turn of it its own way.)
    let drift = now * 0.25;
    let roll = now * 0.09;
    dens.par_chunks_mut(nx).zip(heat.par_chunks_mut(nx)).zip(tex.par_chunks_mut(nx)).enumerate().for_each(|(jj, ((drow, hrow), trow))| {
        let y = ((j0 + jj as i64) as f64 + 0.5) * m;
        for p in parts {
            let e = 1.4 * p.rr;
            if (y - p.c.1).abs() > e {
                continue;
            }
            let sc = 1.0 / (p.rr * 0.3).max(1.0);
            let (ia, ib) = ((((p.c.0 - e) / m).floor() as i64 - i0).max(0), (((p.c.0 + e) / m).ceil() as i64 - i0).min(nx as i64 - 1));
            for ii in ia..=ib {
                let x = ((i0 + ii) as f64 + 0.5) * m;
                let (dx, dy) = (x - p.c.0, y - p.c.1);
                let h = dx * up.0 + dy * up.1;
                let sd = dx * side.0 + dy * side.1;
                let hs = h / (p.rr * if h > 0.0 { 1.0 } else { p.low });
                let ss = sd / p.rr;
                let d = (hs * hs + ss * ss).sqrt();
                if d > 1.4 {
                    continue;
                }
                let (u, w) = (sd * sc + roll, h * sc - drift);
                let n = value(p.seed, u, w);
                let n2 = value(p.seed ^ 0x51DE, u * 2.3 + 7.0 - roll, w * 2.3);
                let edge = 1.0 + 0.45 * (n - 0.5) + 0.2 * (n2 - 0.5);
                let mut k = (((edge - d) * 2.2).clamp(0.0, 1.0)) as f32 * p.alpha;
                if p.holes > 0.0 && (n2 as f32) < p.holes * (0.4 + 0.8 * d as f32) {
                    k *= 0.3;
                }
                drow[ii as usize] += k;
                hrow[ii as usize] += k * p.heat;
                if k > 0.0 {
                    let (u3, w3) = (sd * sc * 3.1, h * sc * 3.1);
                    let mut nn = 0.0;
                    let (mut f, mut amp) = (1.0, 1.0);
                    for o in 0..4u64 {
                        nn += amp * value(p.seed ^ (0x7E70 + o), u3 * f, w3 * f);
                        f *= 2.1;
                        amp *= 0.55;
                    }
                    trow[ii as usize] += k * (nn / 1.95) as f32;
                }
            }
        }
    });
    let light = crate::fx::LIGHT.lock().unwrap().clone();
    let at = |i: i64, j: i64| -> f32 {
        let (a, c) = (i - i0, j - j0);
        if a < 0 || c < 0 || a >= nx as i64 || c >= ny as i64 { 0.0 } else { dens[c as usize * nx + a as usize] }
    };
    // The beams' light in each cell: the nearest beam (over where it
    // enters), falling off with distance past its edge and with the smoke
    // between (marched cell by cell to the beam's axis).
    let beam_lit: Vec<f32> = if shafts.is_empty() {
        Vec::new()
    } else {
        (0..nx * ny)
            .into_par_iter()
            .map(|o| {
                if dens[o] < FIELD_EDGE {
                    return 0.0;
                }
                let (i, j) = (i0 + (o % nx) as i64, j0 + (o / nx) as i64);
                let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
                let mut best = 0.0f64;
                for sh in shafts {
                    let (ex, ey) = (x - sh.entry.0, y - sh.entry.1);
                    let along = ex * sh.way.0 + ey * sh.way.1;
                    if along > 0.0 {
                        continue;
                    }
                    let off = ex * sh.way.1 - ey * sh.way.0;
                    let past = (off.abs() - 0.5 * sh.w).max(0.0);
                    let reach = 4.0 * sh.w + 40.0;
                    if past > 4.0 * reach {
                        continue;
                    }
                    // (Toward the axis, step by step: the smoke in the way.)
                    let n = ((past / m).ceil() as i64).clamp(0, 80);
                    let st = if n > 0 { past / n as f64 } else { 0.0 };
                    let (tx, ty) = (-sh.way.1 * off.signum(), sh.way.0 * off.signum());
                    let mut tau = 0.0f64;
                    for k in 1..n {
                        let q = (x - tx * st * k as f64, y - ty * st * k as f64);
                        tau += at((q.0 / m).floor() as i64, (q.1 / m).floor() as i64) as f64 * st;
                    }
                    let depth = 5.0 * sh.w + 50.0;
                    best = best.max(sh.k * (-past / reach).exp() * (-tau / depth).exp());
                }
                best as f32
            })
            .collect()
    };
    let (ui, uj) = ((up.0 * 2.0).round() as i64, (up.1 * 2.0).round() as i64);
    let cell = |i: i64, j: i64| -> Option<[f32; 4]> {
        let dn = at(i, j);
        if dn < FIELD_EDGE {
            return None;
        }
        let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
        if under(x, y) {
            return None;
        }
        let o = (j - j0) as usize * nx + (i - i0) as usize;
        let hq = (heat[o] / dn) as f64;
        let g = patch(0x5EED, i, j);
        // (Its mottling, carried with each puff.)
        let n = ((tex[o] / dn.max(1e-3)) as f64).clamp(0.0, 1.0);
        // (A block's own roll, for dithering its edge block by block.)
        let gb = dft_sim::noise::unit(dft_sim::noise::hash(0xED6E, i, j, 0)) - 0.5;
        // Its thickness, torn by the fine churn: no even rim round its edge.
        let dn_e = dn * (0.7 + 0.6 * n as f32) + 0.15 * gb as f32;
        if dn_e < FIELD_EDGE {
            return None;
        }
        let c = if hq < 0.8 {
            FIRE.at(0.25 + 0.75 * ((hq * 0.85).min(0.9) + (n - 0.5) * 0.45 + (g - 0.5) * 0.12))
        } else {
            DUST.at(0.15 + 0.6 * ((hq - 0.8) / 0.35).min(1.0) + (n - 0.5) * 0.45 + (g - 0.5) * 0.1)
        };
        // Lit by a beam through it: the beam's light added to the smoke's
        // own colour (the smoke stays smoke, with a blue cast; only its
        // faces nearest the beam go bright), in quarter steps dithered a
        // step (art and cinematic critics, round six: replacing it with the
        // beam's own colours read as a fatter beam).
        let bl = if beam_lit.is_empty() { 0.0 } else { beam_lit[o] };
        let lv = ((bl * 4.0 + g as f32).round().clamp(0.0, 4.0)) / 4.0;
        let c = if lv > 0.0 {
            let ion = ION.0[2];
            let li = bevy::prelude::Color::srgb(ion[0], ion[1], ion[2]).to_linear();
            let lc = bevy::prelude::Color::srgb(c[0], c[1], c[2]).to_linear();
            let k = 0.55 * lv;
            let oc = bevy::prelude::Color::linear_rgb(lc.red + li.red * k, lc.green + li.green * k, lc.blue + li.blue * k).to_srgba();
            [oc.red.clamp(0.0, 1.0), oc.green.clamp(0.0, 1.0), oc.blue.clamp(0.0, 1.0)]
        } else {
            c
        };
        let lv = (lv * 4.0) as usize;
        // Lit from above: its top faces a step lighter, its undersides a
        // step darker (cooled smoke the more).
        let (above, below) = (at(i + ui, j + uj), at(i - ui, j - uj));
        let step = if above < FIELD_EDGE { 0.2 } else if below < FIELD_EDGE { -0.25 } else { 0.0 };
        let fz = (1.0 + step * (0.3 + 0.7 * hq.min(1.0))) as f32;
        let mut c = [(c[0] * fz).min(1.0), (c[1] * fz).min(1.0), (c[2] * fz).min(1.0)];
        if lv == 0 {
            if let Some(lf) = &light {
                let lt = lf.at_smooth(x, y);
                let top = lt[0].max(lt[1]).max(lt[2]);
                if top > 0.004 {
                    let cool = ((hq - 0.5) / 0.4).clamp(0.0, 1.0) as f32;
                    let lev = ((top * SMOKE_CATCH * dn.min(1.0) * cool / SMOKE_CAP * 4.0 + g as f32).round().clamp(0.0, 4.0)) / 4.0;
                    let k = lev * SMOKE_CAP / top;
                    let lc = bevy::prelude::Color::srgb(c[0], c[1], c[2]).to_linear();
                    let oc = bevy::prelude::Color::linear_rgb(lc.red + lt[0] * k, lc.green + lt[1] * k, lc.blue + lt[2] * k).to_srgba();
                    c = [oc.red.clamp(0.0, 1.0), oc.green.clamp(0.0, 1.0), oc.blue.clamp(0.0, 1.0)];
                }
            }
        }
        let a = if dn_e < 0.6 { 0.5 } else if dn_e < 0.9 { 0.75 } else { 1.0 };
        Some([c[0], c[1], c[2], alpha_dither(a, gb)])
    };
    paint_rows(v, m, j0, j0 + ny as i64, |_| [(i0, i0 + nx as i64 - 1), (0, -1)], cell);
    Some(Field { m, i0, j0, nx, ny, dens })
}
