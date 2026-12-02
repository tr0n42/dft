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
use crate::paint::{cell_block, Col, Pos};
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

/// Opacity in quarters (rule 3).
pub fn alpha_step(a: f32) -> f32 {
    ((a.clamp(0.0, 1.0) * 4.0).ceil() / 4.0).min(1.0)
}

/// The block size for something `r` m across, as at most about `blocks`
/// blocks over its area (rule 2): a whole number of the ground's cells as
/// drawn, at least one.
pub fn block_m(v: &View, r: f64, blocks: f64) -> f64 {
    let grid = v.mpp.ceil().max(1.0);
    // (At most a share of the screen across: a cloud far bigger than the
    // screen, as a 1 Gt one is zoomed out, had blocks hundreds of pixels
    // across, its holes big rectangles, a wall of tiles; 1 Dec. Only those
    // on screen are drawn, so that is still a few thousand.)
    let (l, _, rt, _) = v.bounds();
    let most = ((rt - l) / BLOCKS_ACROSS_MIN).max(grid);
    let want = (std::f64::consts::PI * r * r / blocks.max(1.0)).sqrt().min(most);
    (want / grid).round().max(1.0) * grid
}

/// The fewest blocks of one thing across the screen (see `block_m`).
const BLOCKS_ACROSS_MIN: f64 = 80.0;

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
}

/// Paints a cloud (cut off by the ground: `under`).
pub fn cloud(pos: &mut Pos, col: &mut Col, v: &View, k: &Cloud, under: &dyn Fn(f64, f64) -> bool) {
    if k.r <= 0.0 || k.alpha <= 0.0 {
        return;
    }
    let m = block_m(v, k.r, k.blocks);
    let side = (-k.up.1, k.up.0);
    let reach = k.r * k.tall.max(k.low).max(1.0) * 1.35;
    let (l, b, r, t) = v.bounds();
    let (x0, x1) = (((k.c.0 - reach).max(l - m) / m).floor() as i64, ((k.c.0 + reach).min(r + m) / m).ceil() as i64);
    let (y0, y1) = (((k.c.1 - reach).max(b - m) / m).floor() as i64, ((k.c.1 + reach).min(t + m) / m).ceil() as i64);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    // The churn: the noise drifting up through it, slowly (rule 4).
    let drift = k.t * 0.12;
    let sc = 1.0 / (k.r * 0.24).max(1.0);
    for j in y0..y1 {
        for i in x0..x1 {
            let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
            let (dx, dy) = (x - k.c.0, y - k.c.1);
            let h = dx * k.up.0 + dy * k.up.1;
            let s = dx * side.0 + dy * side.1;
            let hs = h / (k.r * if h > 0.0 { k.tall } else { k.low }).max(1e-6);
            let ss = s / k.r;
            let d = (hs * hs + ss * ss).sqrt();
            if d > 1.4 {
                continue;
            }
            // (In the cloud's own frame, so its pattern rises with it.)
            let (nx, ny) = (s * sc, h * sc - drift);
            let n = value(k.seed, nx, ny);
            let n2 = value(k.seed ^ 0x51DE, nx * 2.3 + 7.0, ny * 2.3);
            // Its edge, ragged.
            let edge = 1.0 + k.rag * (n - 0.5) * 0.9 + k.rag * (n2 - 0.5) * 0.35;
            if d > edge {
                continue;
            }
            // Holes as it breaks up, from the edge in (rule 5).
            if k.holes > 0.0 && n2 < k.holes * (0.35 + 0.9 * d) {
                continue;
            }
            if under(x, y) {
                continue;
            }
            // How hot this block is: hottest at the heart; cooling with the
            // cloud, and toward its edge; lumpy (rule 3).
            let q = k.base + (1.0 - k.base) * (k.heat * 0.85 + d * (0.25 + 0.35 * k.heat) + (n - 0.5) * 0.4 + (n2 - 0.5) * 0.25);
            let c = k.pal.at(q);
            // Lit from above (rule 6): its top a step lighter, its
            // underside a step or two darker, the more so once it has
            // cooled (fire lights itself). In steps, lumpy at the edges.
            let hn = hs + (n2 - 0.5) * 0.3;
            let step = if hn > 0.45 { 0.22 } else if hn > 0.15 { 0.1 } else if hn < -0.45 { -0.32 } else if hn < -0.1 { -0.16 } else { 0.0 };
            let f = (1.0 + step * (0.3 + 0.7 * k.heat.min(1.0))) as f32;
            let c = [(c[0] * f).min(1.0), (c[1] * f).min(1.0), (c[2] * f).min(1.0)];
            let rim = if d > edge - 0.08 { 0.75 } else { 1.0 };
            let a = alpha_step(k.alpha * rim);
            cell_block(pos, col, v, x, y, m, [c[0], c[1], c[2], a]);
        }
    }
}

/// A big faint glow (air lit up round a blast): rings of blocks in steps of
/// strength, thinning out at its edge (rule 1: not a soft disc), cut off
/// by the ground. `f(d)` gives the colour and strength at `d` (0 middle, 1
/// edge).
pub fn glow(pos: &mut Pos, col: &mut Col, v: &View, c: (f64, f64), r: f64, seed: u64, under: &dyn Fn(f64, f64) -> bool, f: impl Fn(f64) -> [f32; 4]) {
    if r <= 0.0 {
        return;
    }
    let m = block_m(v, r, 9_000.0);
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
            let mut k = f(d);
            // (Its strength in steps; past the middle, thinned out block by
            // block, as dithered as the ground's own looks.)
            k[3] = alpha_step(k[3] * 1.15) * 0.8;
            let thin = d * d;
            if crate::rnd::unit(seed ^ 0x6100, ((i as u64) << 32) ^ (j as u64 & 0xFFFF_FFFF)) < thin * 0.6 {
                continue;
            }
            cell_block(pos, col, v, x, y, m, k);
        }
    }
}
