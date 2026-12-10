//! The ion cannon's plume as a fluid (the art critic's challenge, 9 Dec:
//! "carry the smoke as a fluid, the way the base surge already is"; and
//! Benjamin: "a lot of material would be caught up in the smoke, disrupting
//! it, and making it go in all kinds of directions... against a very
//! ordered beam of energy").
//!
//! A grid round the beam's mouth, the world's solid cells its walls (as
//! flow.rs's surges): each pulse's jets pour hot, dusty gas into it at
//! their own speeds and ways (`inject`); the molten chunks flying through
//! it shove it along their paths and tear holes in it (`stir`). The gas
//! rises by its heat, sinks by its dust, curls on itself (vorticity
//! confinement keeps the eddies the coarse grid would smear away), cools
//! and thins; its dust, heat and lumpiness are carried with it. So the
//! plume's shape comes from how the gas moves, not from shapes laid down.
//!
//! Painted at the ground's grain: thick enough cells drawn in steps of
//! opacity, torn at the edge by the lumpiness it carries; coloured by its
//! heat (FIRE cooling to DUST); a step lighter where its top faces the sky
//! and darker underneath; lit by the beams through it (`Shaft`: each block
//! by how far it is past the beam's edge and how much smoke is between, so
//! clumps throw shadows, the smoke keeping its own colours with a blue
//! cast); and catching the one light pass where cooled.
use crate::look::{alpha_dither, patch, Shaft, DUST, FIRE, ION};
use crate::view::View;
use dft_sim::noise::value;
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// Cells along the grid's longer side.
const CELLS: f64 = 240.0;
/// The longest step (game s).
const STEP_S: f64 = 1.0 / 20.0;
/// How hard its heat lifts it and its dust pulls it down (m/s^2 at 1).
const LIFT: f32 = 13.0;
const WEIGHT: f32 = 3.5;
/// How quickly its wind dies (a share a second), its heat goes (s), and its
/// dust thins out (s).
const DRAG: f32 = 0.14;
const COOL_S: f32 = 9.0;
/// How quickly its glow fades (s).
const GLOW_S: f32 = 0.6;
const THIN_S: f32 = 70.0;
/// How hard it curls (vorticity confinement, in cells).
const CURL: f32 = 3.2;
/// How fast it spreads into the air round it (m^2/s): a plume drawing in
/// air and swelling as it goes (entrainment), which the grid can't.
const SPREAD: f32 = 140.0;
/// How thick a cell must be to be drawn.
const EDGE: f32 = 0.14;

/// Hot, dusty gas poured in: where, its speed (m/s, world), over what
/// radius (m), how much dust (1 a thick puff), how hot (0..2).
#[derive(Clone, Copy)]
pub struct Source {
    pub at: (f64, f64),
    pub vel: (f64, f64),
    pub r: f64,
    pub dust: f32,
    pub heat: f32,
    /// A knot: carried and stirred by the gas but drawn as a body of its
    /// own, growing as it goes (each pulse's jets); else only gas (the heavy
    /// share, runners, wakes), drawn as the gas.
    pub knot: bool,
    /// How much rock it carries (0 none .. 1 too laden to rise).
    pub load: f32,
}

/// A knot of smoke and rock a pulse throws (cinematic critic's challenge,
/// round eight: "make the pulse the plume's heartbeat... many distinct
/// bodies rather than one fluid smoothing them out"): carried by the gas's
/// wind, growing as it travels (drawing in air), cooling and thinning.
#[derive(Clone, Copy)]
struct Knot {
    p: (f64, f64),
    r0: f64,
    travel: f64,
    dust: f32,
    heat: f32,
    born: f64,
    life: f64,
    seed: u64,
    /// Its speed now (m/s, world): it is stretched along it.
    vel: (f64, f64),
    /// How much rock it still carries (dropped over some seconds), and its
    /// own speed up (rising by its heat, sinking by its rock) and along the
    /// ground (once it has fallen back and runs out as a current): column
    /// collapse, as in a volcanic eruption (cinematic critic's challenge,
    /// round twelve). Laden, it falls back and races out along the ground;
    /// as it drops its rock it turns buoyant and lifts off again, a
    /// secondary plume away from the beam.
    load: f32,
    w_own: f64,
    run: f64,
}

struct Plume {
    x0: f64,
    y0: f64,
    h: f64,
    nx: usize,
    ny: usize,
    up: (f32, f32),
    u: Vec<f32>,
    v: Vec<f32>,
    d: Vec<f32>,
    heat: Vec<f32>,
    /// How freshly hot (glowing): cools in a second or two, while `heat`
    /// (which lifts it) lasts.
    glow: Vec<f32>,
    lump: Vec<f32>,
    /// Where each cell's gas was poured in (m, from the grid's corner),
    /// carried with it: its texture is drawn from these, so it travels
    /// with the gas instead of the gas sliding under a fixed pattern (art
    /// critic's challenge, round eleven).
    tu: Vec<f32>,
    tv: Vec<f32>,
    /// A channel the beam bores through its own smoke (where it enters,
    /// its way, its width, how hard): the air it heats shoves the smoke
    /// aside (cinematic critic's challenge, round eleven).
    channel: Option<((f64, f64), (f64, f64), f64, f64)>,
    solid: Vec<bool>,
    walls_t: f64,
    t: f64,
    /// When it was last fed (game s): forgotten a while after.
    fed_t: f64,
    seed: u64,
    /// How much heavier its dust is than at first (1; up to 3 as it settles
    /// out after the beam ends).
    settle: f32,
    /// The gas that is drawn as gas (the heavy share rolling out, wakes): the
    /// knots' gas moves the fluid but is drawn as the knots.
    show: Vec<f32>,
    knots: Vec<Knot>,
    /// The beam's light in it last frame, and when: it fades out over
    /// LIT_FADE_S, so a pulse doesn't blink the whole plume (art critic,
    /// round ten).
    lit_prev: Vec<f32>,
    lit_t: f64,
    /// Its picture as last worked out (runs of blocks), and for what: its
    /// step, the block size and the part of the world it covers. It is
    /// worked out again only when it has stepped (20 times a second) or the
    /// view has moved well away; the frames between put the same blocks out
    /// (perf, 10 Dec: the smoke only moves when it steps anyway).
    runs: Vec<crate::look::BlockRun>,
    runs_key: (f64, f64, i64, i64, i64, i64),
}

/// How long a knot is drawn as its own body (s).
const KNOT_OWN_S: f64 = 6.0;

/// How long the light in the smoke takes to fade (s).
const LIT_FADE_S: f32 = 0.45;

/// Time spent per stage (DFT_PLUMEPROF): walls, step, light, knots, paint, put out (ns).
pub static PROF: [std::sync::atomic::AtomicU64; 6] = [const { std::sync::atomic::AtomicU64::new(0) }; 6];
fn prof(i: usize, t: std::time::Instant) {
    PROF[i].fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
}

/// sRGB to linear and back by table (perf: each block's light was three
/// powers each way).
static TO_LIN: LazyLock<Vec<f32>> = LazyLock::new(|| (0..4096).map(|i| bevy::prelude::Color::srgb(i as f32 / 4095.0, 0.0, 0.0).to_linear().red).collect());
static TO_SRGB: LazyLock<Vec<f32>> = LazyLock::new(|| (0..16384).map(|i| bevy::prelude::Color::linear_rgb(i as f32 / 16383.0, 0.0, 0.0).to_srgba().red).collect());
fn s2l(c: f32) -> f32 {
    TO_LIN[(c.clamp(0.0, 1.0) * 4095.0 + 0.5) as usize]
}
fn l2s(c: f32) -> f32 {
    TO_SRGB[(c.clamp(0.0, 1.0) * 16383.0 + 0.5) as usize]
}

static PLUMES: LazyLock<Mutex<HashMap<u64, Plume>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

impl Plume {
    fn new(seed: u64, mouth: (f64, f64), reach: f64, now: f64) -> Plume {
        let rr = mouth.0.hypot(mouth.1).max(1.0);
        let up = (mouth.0 / rr, mouth.1 / rr);
        let side = (-up.1, up.0);
        // Round the mouth: a reach either side, a little under it, nearly
        // twice it above.
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for (a, z) in [(-reach, -0.25 * reach), (reach, -0.25 * reach), (-reach, 1.75 * reach), (reach, 1.75 * reach)] {
            let p = (mouth.0 + side.0 * a + up.0 * z, mouth.1 + side.1 * a + up.1 * z);
            (x0, y0, x1, y1) = (x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1));
        }
        let h = ((x1 - x0).max(y1 - y0) / CELLS).ceil().max(2.0);
        let (x0, y0) = ((x0 / h).floor() * h, (y0 / h).floor() * h);
        let nx = ((x1 - x0) / h).ceil() as usize + 1;
        let ny = ((y1 - y0) / h).ceil() as usize + 1;
        let n = nx * ny;
        Plume { x0, y0, h, nx, ny, up: (up.0 as f32, up.1 as f32), u: vec![0.0; n], v: vec![0.0; n], d: vec![0.0; n], heat: vec![0.0; n], glow: vec![0.0; n], lump: vec![0.5; n], tu: vec![0.0; n], tv: vec![0.0; n], channel: None, solid: vec![false; n], walls_t: f64::NEG_INFINITY, t: now, fed_t: now, seed, settle: 1.0, show: vec![0.0; n], knots: Vec::new(), lit_prev: vec![0.0; n], lit_t: f64::NEG_INFINITY, runs: Vec::new(), runs_key: (f64::NAN, 0.0, 0, 0, 0, 0) }
    }

    fn sample(&self, f: &[f32], fx: f32, fy: f32, own: f32) -> f32 {
        let (gx, gy) = (fx - 0.5, fy - 0.5);
        let (i0, j0) = (gx.floor(), gy.floor());
        let (tx, ty) = (gx - i0, gy - j0);
        let get = |i: f32, j: f32| -> f32 {
            if i < 0.0 || j < 0.0 || i >= self.nx as f32 || j >= self.ny as f32 {
                return 0.0;
            }
            let k = i as usize + j as usize * self.nx;
            if self.solid[k] {
                own
            } else {
                f[k]
            }
        };
        let a = get(i0, j0) * (1.0 - tx) + get(i0 + 1.0, j0) * tx;
        let b = get(i0, j0 + 1.0) * (1.0 - tx) + get(i0 + 1.0, j0 + 1.0) * tx;
        a * (1.0 - ty) + b * ty
    }

    /// Its value at a world point, between cells.
    fn at(&self, f: &[f32], p: (f64, f64)) -> f32 {
        self.sample(f, ((p.0 - self.x0) / self.h) as f32, ((p.1 - self.y0) / self.h) as f32, 0.0)
    }

    fn walls(&mut self, open: &(dyn Fn(i64, i64) -> bool + Sync)) {
        let (nx, x0, y0, h) = (self.nx, self.x0, self.y0, self.h);
        self.solid = (0..self.nx * self.ny)
            .into_par_iter()
            .map(|k| {
                let (i, j) = (k % nx, k / nx);
                [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
                    .iter()
                    .filter(|(a, b)| !open((x0 + (i as f64 + a) * h).floor() as i64, (y0 + (j as f64 + b) * h).floor() as i64))
                    .count()
                    >= 3
            })
            .collect();
        for k in 0..self.solid.len() {
            if self.solid[k] {
                self.u[k] = 0.0;
                self.v[k] = 0.0;
                self.d[k] = 0.0;
                self.show[k] = 0.0;
                self.heat[k] = 0.0;
                self.glow[k] = 0.0;
            }
        }
    }

    /// Pours a source in.
    fn inject(&mut self, s: &Source) {
        let r = s.r.max(self.h * 1.2);
        let (ia, ib) = ((((s.at.0 - r - self.x0) / self.h).floor() as i64).max(0), (((s.at.0 + r - self.x0) / self.h).ceil() as i64).min(self.nx as i64 - 1));
        let (ja, jb) = ((((s.at.1 - r - self.y0) / self.h).floor() as i64).max(0), (((s.at.1 + r - self.y0) / self.h).ceil() as i64).min(self.ny as i64 - 1));
        for j in ja..=jb {
            for i in ia..=ib {
                let k = i as usize + j as usize * self.nx;
                if self.solid[k] {
                    continue;
                }
                let (x, y) = (self.x0 + (i as f64 + 0.5) * self.h, self.y0 + (j as f64 + 0.5) * self.h);
                let q = 1.0 - ((x - s.at.0).hypot(y - s.at.1) / r).min(1.0);
                if q <= 0.0 {
                    continue;
                }
                // (Poured in ragged lumps, never a smooth disc: art and
                // cinematic critics, round eleven.)
                let rag = value(self.seed ^ 0x8A6 ^ ((s.at.0 * 3.0) as i64 as u64), x / (0.35 * r + 2.0), y / (0.35 * r + 2.0)) as f32;
                let w = (q * q * (3.0 - 2.0 * q)) as f32 * (0.25 + 1.5 * rag).min(1.3);
                if w <= 0.0 {
                    continue;
                }
                self.d[k] += s.dust * w;
                // (Knots' gas shown faintly too: a veil joining them, so
                // knots rising in a line read as one torn column, not beads.)
                self.show[k] += s.dust * w * if s.knot { 0.12 } else { 1.0 };
                // (Its heat as much as its dust carries: `heat` per dust is
                // how hot it is.)
                self.heat[k] += s.heat * s.dust * w;
                self.glow[k] += s.heat * s.dust * w;
                let f = w.min(1.0);
                self.u[k] += (s.vel.0 as f32 - self.u[k]) * f;
                self.v[k] += (s.vel.1 as f32 - self.v[k]) * f;
                // (Its lumpiness, picked up where it comes in: each puff its
                // own.)
                let n = value(self.seed ^ ((s.at.0 * 7.0 + s.at.1 * 3.0) as i64 as u64), x / (0.3 * r + 2.0), y / (0.3 * r + 2.0)) as f32;
                self.lump[k] += (n - self.lump[k]) * f;
                self.tu[k] += ((x - self.x0) as f32 - self.tu[k]) * f;
                self.tv[k] += ((y - self.y0) as f32 - self.tv[k]) * f;
            }
        }
    }

    /// A knot's smoke laid into the shown gas where it is (its body as it
    /// stands, a ragged disc), its lumpiness from its own dice.
    fn hand_over(&mut self, at: (f64, f64), rr: f64, a: f32, heat: f32, seed: u64) {
        let r = rr.max(self.h * 1.5);
        let (ia, ib) = ((((at.0 - r - self.x0) / self.h).floor() as i64).max(0), (((at.0 + r - self.x0) / self.h).ceil() as i64).min(self.nx as i64 - 1));
        let (ja, jb) = ((((at.1 - r - self.y0) / self.h).floor() as i64).max(0), (((at.1 + r - self.y0) / self.h).ceil() as i64).min(self.ny as i64 - 1));
        for j in ja..=jb {
            for i in ia..=ib {
                let k = i as usize + j as usize * self.nx;
                if self.solid[k] {
                    continue;
                }
                let (x, y) = (self.x0 + (i as f64 + 0.5) * self.h, self.y0 + (j as f64 + 0.5) * self.h);
                let d = (x - at.0).hypot(y - at.1) / r;
                let n = value(seed ^ 0x4A0D, x / (0.4 * r + 2.0), y / (0.4 * r + 2.0));
                let q = ((1.0 + 0.4 * (n - 0.5) - d) * 2.0).clamp(0.0, 1.0) as f32;
                if q <= 0.0 {
                    continue;
                }
                self.show[k] += 2.6 * a * q;
                self.heat[k] += 0.3 * heat * a * q;
                self.lump[k] += (n as f32 - self.lump[k]) * (0.5 * q);
            }
        }
    }

    /// A chunk flying through: the gas shoved along with it and thinned
    /// where it passes (a hole torn behind it).
    fn stir(&mut self, at: (f64, f64), vel: (f64, f64), r: f64, dt: f32) {
        let r = r.max(self.h * 1.5);
        let (ci, cj) = (((at.0 - self.x0) / self.h) as i64, ((at.1 - self.y0) / self.h) as i64);
        let n = (r / self.h).ceil() as i64;
        for j in (cj - n).max(0)..=(cj + n).min(self.ny as i64 - 1) {
            for i in (ci - n).max(0)..=(ci + n).min(self.nx as i64 - 1) {
                let k = i as usize + j as usize * self.nx;
                if self.solid[k] {
                    continue;
                }
                let (x, y) = (self.x0 + (i as f64 + 0.5) * self.h, self.y0 + (j as f64 + 0.5) * self.h);
                let q = (1.0 - ((x - at.0).hypot(y - at.1) / r).min(1.0)) as f32;
                if q <= 0.0 {
                    continue;
                }
                // (Ahead of it only: what lies behind, its own trail, is
                // left where it was laid; ahead, the gas is pushed aside and
                // torn: art critic, round seven.)
                let (ex, ey) = (x - at.0, y - at.1);
                let ahead = ex * vel.0 + ey * vel.1;
                if ahead < 0.0 {
                    // Behind it: its wake, the gas dragged along after it
                    // (cinematic critic's challenge, round ten: debris that
                    // drags the smoke, not only punches it).
                    let f = (q * 3.0 * dt).min(1.0);
                    self.u[k] += (0.45 * vel.0 as f32 - self.u[k]) * f;
                    self.v[k] += (0.45 * vel.1 as f32 - self.v[k]) * f;
                    continue;
                }
                let sp = vel.0.hypot(vel.1).max(1e-6);
                let (px, py) = (-vel.1 / sp, vel.0 / sp);
                let sg = if ex * px + ey * py >= 0.0 { 1.0 } else { -1.0 };
                let f = (q * 6.0 * dt).min(1.0);
                self.u[k] += ((0.35 * px * sg * sp) as f32 - self.u[k]) * f;
                self.v[k] += ((0.35 * py * sg * sp) as f32 - self.v[k]) * f;
                self.d[k] *= 1.0 - 0.8 * f;
                self.show[k] *= 1.0 - 0.8 * f;
            }
        }
    }

    fn step(&mut self, dt: f32) {
        let (nx, ny, h) = (self.nx, self.ny, self.h as f32);
        let up = self.up;
        let weight = WEIGHT * self.settle;
        // Heat lifts it, dust weighs it down; its wind dying; heat going;
        // dust thinning.
        let keep = (-DRAG * dt).exp();
        let cool = (-dt / COOL_S).exp();
        let thin = (-dt / THIN_S).exp();
        let fade = (-dt / GLOW_S).exp();
        self.glow.par_iter_mut().for_each(|g| *g *= fade);
        {
            let solid = &self.solid;
            self.u.par_iter_mut().zip(self.v.par_iter_mut()).zip(self.d.par_iter_mut()).zip(self.heat.par_iter_mut()).enumerate().with_min_len(4096).for_each(|(k, (((u, v), d), ht))| {
                if solid[k] {
                    return;
                }
                let a = if *d > 1e-3 { LIFT * (*ht / (*d + 0.3)).min(2.0) - weight * *d / (*d + 2.0) } else { 0.0 };
                *u = (*u + a * up.0 * dt) * keep;
                *v = (*v + a * up.1 * dt) * keep;
                *ht *= cool;
                *d *= thin;
            });
        }
        // Curling: the spin the grid would smear out, put back (vorticity
        // confinement), where there is gas.
        {
            let (u, v, d, solid) = (&self.u, &self.v, &self.d, &self.solid);
            let w: Vec<f32> = (0..nx * ny)
                .into_par_iter()
                .map(|k| {
                    let (i, j) = (k % nx, k / nx);
                    if i == 0 || j == 0 || i + 1 >= nx || j + 1 >= ny || solid[k] {
                        return 0.0;
                    }
                    (v[k + 1] - v[k - 1] - u[k + nx] + u[k - nx]) * 0.5 / h
                })
                .collect();
            let f: Vec<(f32, f32)> = (0..nx * ny)
                .into_par_iter()
                .map(|k| {
                    let (i, j) = (k % nx, k / nx);
                    if i < 2 || j < 2 || i + 2 >= nx || j + 2 >= ny || solid[k] || d[k] < 0.02 {
                        return (0.0, 0.0);
                    }
                    let (gx, gy) = ((w[k + 1].abs() - w[k - 1].abs()) * 0.5, (w[k + nx].abs() - w[k - nx].abs()) * 0.5);
                    let l = (gx * gx + gy * gy).sqrt() + 1e-6;
                    let (nxv, nyv) = (gx / l, gy / l);
                    (CURL * h * nyv * w[k], -CURL * h * nxv * w[k])
                })
                .collect();
            self.u.par_iter_mut().zip(self.v.par_iter_mut()).zip(f.par_iter()).for_each(|((u, v), &(fx, fy))| {
                *u += fx * dt;
                *v += fy * dt;
            });
        }
        // No wind into the ground beside a cell.
        for j in 0..ny {
            for i in 0..nx {
                let k = i + j * nx;
                if self.solid[k] {
                    continue;
                }
                if i + 1 < nx && self.solid[k + 1] && self.u[k] > 0.0 || i > 0 && self.solid[k - 1] && self.u[k] < 0.0 {
                    self.u[k] = 0.0;
                }
                if j + 1 < ny && self.solid[k + nx] && self.v[k] > 0.0 || j > 0 && self.solid[k - nx] && self.v[k] < 0.0 {
                    self.v[k] = 0.0;
                }
            }
        }
        // Carried by its own wind (traced back along it).
        let n = nx * ny;
        let mut nu = vec![0.0f32; n];
        let mut nv = vec![0.0f32; n];
        let mut nd = vec![0.0f32; n];
        let mut nh = vec![0.0f32; n];
        let mut nl = vec![0.5f32; n];
        let mut ng = vec![0.0f32; n];
        let mut ns = vec![0.0f32; n];
        {
            let me = &*self;
            nu.par_chunks_mut(nx).zip(nv.par_chunks_mut(nx)).zip(nd.par_chunks_mut(nx)).zip(nh.par_chunks_mut(nx)).zip(nl.par_chunks_mut(nx)).zip(ng.par_chunks_mut(nx)).enumerate().for_each(|(j, (((((ou, ov), od), oh), ol), og))| {
                for i in 0..nx {
                    let k = i + j * nx;
                    if me.solid[k] {
                        ol[i] = me.lump[k];
                        continue;
                    }
                    let (fx, fy) = ((i as f32 + 0.5) - me.u[k] * dt / h, (j as f32 + 0.5) - me.v[k] * dt / h);
                    ou[i] = me.sample(&me.u, fx, fy, 0.0);
                    ov[i] = me.sample(&me.v, fx, fy, 0.0);
                    od[i] = me.sample(&me.d, fx, fy, me.d[k]);
                    oh[i] = me.sample(&me.heat, fx, fy, me.heat[k]);
                    og[i] = me.sample(&me.glow, fx, fy, me.glow[k]);
                    let l = me.sample(&me.lump, fx, fy, me.lump[k]);
                    ol[i] = if od[i] > 1e-3 { l } else { me.lump[k] };
                }
            });
        }
        // Swelling into the air round it.
        let dm = (SPREAD * dt / (h * h)).min(0.2);
        let solid = &self.solid;
        let spread = |src: &Vec<f32>| -> Vec<f32> {
            let mut out = src.clone();
            out.par_chunks_mut(nx).enumerate().for_each(|(j, row)| {
                if j == 0 || j + 1 >= ny {
                    return;
                }
                for i in 1..nx - 1 {
                    let k = i + j * nx;
                    if solid[k] {
                        continue;
                    }
                    let n = |kk: usize| if solid[kk] { src[k] } else { src[kk] };
                    row[i] = src[k] + dm * (n(k - 1) + n(k + 1) + n(k - nx) + n(k + nx) - 4.0 * src[k]);
                }
            });
            out
        };
        self.d = spread(&nd);
        self.heat = spread(&nh);
        self.glow = spread(&ng);
        // (The shown gas carried the same way.)
        {
            let me = &*self;
            ns.par_chunks_mut(nx).enumerate().for_each(|(j, os)| {
                for i in 0..nx {
                    let k = i + j * nx;
                    if me.solid[k] {
                        continue;
                    }
                    let (fx, fy) = ((i as f32 + 0.5) - me.u[k] * dt / h, (j as f32 + 0.5) - me.v[k] * dt / h);
                    os[i] = me.sample(&me.show, fx, fy, me.show[k]) * thin;
                }
            });
        }
        self.show = spread(&ns);
        // The beam's channel: the air it heats shoving the smoke aside.
        if let Some((entry, way, bw, kc)) = self.channel {
            let half = 2.0 * bw + 3.0 * self.h;
            let push = (32.0 + 1.0 * bw) as f32 * kc as f32;
            let (x0, y0, hh) = (self.x0, self.y0, self.h);
            let solid = &self.solid;
            self.u.par_chunks_mut(nx).zip(self.v.par_chunks_mut(nx)).zip(self.d.par_chunks_mut(nx)).zip(self.show.par_chunks_mut(nx)).enumerate().for_each(|(j, (((u, v), d), sh))| {
                for i in 0..nx {
                    let k = i + j * nx;
                    if solid[k] {
                        continue;
                    }
                    let (x, y) = (x0 + (i as f64 + 0.5) * hh, y0 + (j as f64 + 0.5) * hh);
                    let (ex, ey) = (x - entry.0, y - entry.1);
                    if ex * way.0 + ey * way.1 > 0.0 {
                        continue;
                    }
                    let off = ex * way.1 - ey * way.0;
                    if off.abs() > half {
                        continue;
                    }
                    let q = (1.0 - off.abs() / half) as f32;
                    let sg = if off >= 0.0 { 1.0 } else { -1.0 };
                    let (px, py) = ((way.1 * sg) as f32, (-way.0 * sg) as f32);
                    let f = (q * 4.0 * dt).min(1.0);
                    u[i] += (px * push - u[i]) * f;
                    v[i] += (py * push - v[i]) * f;
                    let thin = 1.0 - (q * 1.5 * dt).min(0.5);
                    d[i] *= thin;
                    sh[i] *= thin;
                }
            });
        }
        // The knots: carried by the wind where they are, growing as they go.
        let (x0, y0) = (self.x0, self.y0);
        let me_u = self.u.clone();
        let me_v = self.v.clone();
        let sampler = |f: &[f32], p: (f64, f64)| self.sample(f, ((p.0 - x0) / self.h) as f32, ((p.1 - y0) / self.h) as f32, 0.0);
        let moves: Vec<(f64, f64)> = self.knots.iter().map(|kn| (sampler(&me_u, kn.p) as f64, sampler(&me_v, kn.p) as f64)).collect();
        let (upx, upy) = (self.up.0 as f64, self.up.1 as f64);
        let (sx, sy) = (-upy, upx);
        let centre = self.channel.map(|c| c.0);
        let t_now = self.t;
        let (nx_, ny_, hh_) = (self.nx, self.ny, self.h);
        let solid_at = |p: (f64, f64)| -> bool {
            let (i, j) = (((p.0 - x0) / hh_) as i64, ((p.1 - y0) / hh_) as i64);
            i >= 0 && j >= 0 && (i as usize) < nx_ && (j as usize) < ny_ && self.solid[i as usize + j as usize * nx_]
        };
        let hits: Vec<bool> = self.knots.iter().zip(moves.iter()).map(|(kn, &(u, v))| {
            let q = (kn.p.0 + (u + upx * kn.w_own + sx * kn.run) * dt as f64, kn.p.1 + (v + upy * kn.w_own + sy * kn.run) * dt as f64);
            solid_at(q)
        }).collect();
        for ((kn, (u, v)), hit) in self.knots.iter_mut().zip(moves).zip(hits) {
            let dtf = dt as f64;
            let age = t_now - kn.born;
            let hot = kn.heat as f64 * (-(age / 6.0)).exp();
            // Its own rise or fall: heat lifts it, rock drags it down.
            kn.w_own += (7.0 * hot - 11.0 * kn.load as f64) * dtf;
            kn.w_own *= (-0.5 * dtf).exp();
            kn.run *= (-dtf / 6.0).exp();
            kn.load *= (-dt / 5.0).exp();
            if hit {
                // Fallen back onto the ground: it runs out along it, away
                // from the beam, as a current.
                let away = match centre {
                    Some(c) => if (kn.p.0 - c.0) * sx + (kn.p.1 - c.1) * sy >= 0.0 { 1.0 } else { -1.0 },
                    None => if kn.run >= 0.0 { 1.0 } else { -1.0 },
                };
                kn.run += away * (kn.w_own.abs() * 0.9 + 4.0);
                kn.w_own = kn.w_own.abs() * 0.1;
            }
            let (mu, mv) = (u + upx * kn.w_own + sx * kn.run, v + upy * kn.w_own + sy * kn.run);
            kn.p.0 += mu * dtf;
            kn.p.1 += mv * dtf;
            kn.travel += mu.hypot(mv) * dtf;
            kn.vel = (mu, mv);
        }
        self.u = nu;
        self.v = nv;
        self.lump = nl;
    }
}

/// Pours `sources` into beam `id`'s plume (made round `mouth`, `reach` m
/// either side, if it isn't there yet) and has `stirs` (chunks: where, their
/// speed, their radius) shove it; steps it to the game's clock `now`.
pub fn feed(id: u64, mouth: (f64, f64), reach: f64, now: f64, sources: &[Source], stirs: &[((f64, f64), (f64, f64), f64)], settle: f32, channel: Option<((f64, f64), (f64, f64), f64, f64)>, open: &(dyn Fn(i64, i64) -> bool + Sync)) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    ps.retain(|_, p| now - p.fed_t < 60.0 && now >= p.t - 1.0);
    let p = ps.entry(id).or_insert_with(|| Plume::new(id, mouth, reach, now));
    p.settle = settle;
    p.channel = channel;
    if !sources.is_empty() {
        p.fed_t = now;
    }
    if now - p.t > 0.5 {
        p.t = now - 0.5;
    }
    for s in sources.iter().filter(|s| s.knot) {
        if p.knots.len() < 400 {
            let k = p.knots.len() as u64;
            p.knots.push(Knot { p: s.at, r0: (s.r * 0.22).min(30.0), travel: 0.0, dust: s.dust, heat: s.heat, born: now, life: 13.0, seed: p.seed ^ (k << 12) ^ ((now * 10.0) as u64), vel: s.vel, load: s.load, w_own: 0.0, run: 0.0 });
        }
    }
    // (A knot is its own body while young and churning; after KNOT_OWN_S it
    // hands its smoke to the fluid's shown gas and is no longer drawn on
    // its own: a level of detail, as old smoke is diffuse anyway; perf.)
    let mut handed = Vec::new();
    p.knots.retain(|k| {
        if now - k.born >= KNOT_OWN_S {
            handed.push(*k);
            false
        } else {
            now - k.born < k.life
        }
    });
    for k in handed {
        let age = now - k.born;
        let rr = k.r0 * (1.0 + age / 4.0).powf(0.45) + 0.12 * k.travel;
        let a = (k.dust / 24.0).min(1.0) * crate::look::envelope(age, k.life, 0.15, 0.5 * k.life) as f32;
        p.hand_over(k.p, rr, a, k.heat * (-(age / 6.0) as f32).exp(), k.seed);
    }
    let mut first = true;
    // (Stepped 20 times a second, not every frame: the fluid is coarse and
    // slow beside the frame rate; perf, 9 Dec.)
    while now - p.t >= STEP_S {
        if now - p.walls_t > 0.5 || p.walls_t > now {
            let tw = std::time::Instant::now();
            p.walls(open);
            prof(0, tw);
            p.walls_t = now;
        }
        let dt = STEP_S as f32;
        if first {
            for s in sources {
                p.inject(s);
            }
            first = false;
        }
        for &(at, vel, r) in stirs {
            p.stir(at, vel, r, dt);
        }
        let ts = std::time::Instant::now();
        p.step(dt);
        prof(1, ts);
        p.t += dt as f64;
    }
    if first {
        for s in sources {
            p.inject(s);
        }
    }
}

/// How thick beam `id`'s plume is at `p` (0 none; about 0.15 its edge).
pub fn density(id: u64, p: (f64, f64)) -> f32 {
    let ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    ps.get(&id).map_or(0.0, |pl| pl.at(&pl.d, p))
}

/// A light in the plume besides the beams: a lightning bolt's path (from,
/// to) and its strength this frame.
pub type Flash = ((f64, f64), (f64, f64), f32);

/// Paints every plume, lit by `shafts` and `flashes`, cut off by the ground
/// (`under`). At `now`.
pub fn draw(v: &View, grid: f64, now: f64, under: &(dyn Fn(f64, f64) -> bool + Sync), shafts: &[Shaft], flashes: &[Flash], ids: &[u64]) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    let light = crate::fx::LIGHT.lock().unwrap().clone();
    let (l, b, r, t) = v.bounds();
    for (id, p) in ps.iter_mut() {
        if !ids.contains(id) {
            continue;
        }
        let (px1, py1) = (p.x0 + p.nx as f64 * p.h, p.y0 + p.ny as f64 * p.h);
        if p.x0.max(l) >= px1.min(r) || p.y0.max(b) >= py1.min(t) {
            continue;
        }
        // (Worked out over the view and a margin round it, in steps of 64
        // blocks, so a small pan or a shake doesn't make it work it all out
        // again.)
        let g0 = grid.max(1.0);
        let q = 64.0 * g0;
        let (mx, my) = (0.3 * (r - l), 0.3 * (t - b));
        let vb = (((l - mx) / q).floor() * q, ((b - my) / q).floor() * q, ((r + mx) / q).ceil() * q, ((t + my) / q).ceil() * q);
        let bb = (p.x0.max(vb.0), p.y0.max(vb.1), px1.min(vb.2), py1.min(vb.3));
        if bb.2 <= bb.0 || bb.3 <= bb.1 {
            continue;
        }
        let key = (p.t, g0, (vb.0 / q) as i64, (vb.1 / q) as i64, (vb.2 / q) as i64, (vb.3 / q) as i64);
        if key == p.runs_key {
            let tp = std::time::Instant::now();
            crate::look::put_runs(v, g0, &p.runs);
            prof(5, tp);
            continue;
        }
        p.runs_key = key;
        let (nx, ny, h) = (p.nx, p.ny, p.h);
        // ---- The beam's light, worked out on the plume's own grid (the art
        // critic's challenge, round eight): the cells the beam (and any bolt)
        // passes through are its sources; from them it passes cell to cell,
        // dimming with distance (by the beam's width: Benjamin, "scale it
        // with the actual beam width") and with the smoke it passes through.
        // So the lit part takes the smoke's shape (lit faces, dark pockets
        // behind thick clumps, further through thin wisps), and it goes out
        // with its source: no ghost column.
        let mut lit = vec![0.0f32; nx * ny];
        let mut reach = 0.0f64;
        for sh in shafts {
            reach = reach.max(2.5 * sh.w + 3.0 * h);
            let n = ((1.8 * (px1 - p.x0 + py1 - p.y0)) / h) as i64;
            for k in 0..n {
                let d = k as f64 * 0.5 * h;
                let q = (sh.entry.0 - sh.way.0 * d, sh.entry.1 - sh.way.1 * d);
                let (i, j) = (((q.0 - p.x0) / h) as i64, ((q.1 - p.y0) / h) as i64);
                if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                    continue;
                }
                let half = ((0.5 * sh.w / h).floor() as i64).max(0);
                let side = (-sh.way.1, sh.way.0);
                for o in -half..=half {
                    let (ii, jj) = (((q.0 + side.0 * o as f64 * h - p.x0) / h) as i64, ((q.1 + side.1 * o as f64 * h - p.y0) / h) as i64);
                    if ii >= 0 && jj >= 0 && (ii as usize) < nx && (jj as usize) < ny {
                        let kk = ii as usize + jj as usize * nx;
                        lit[kk] = lit[kk].max(sh.k as f32);
                    }
                }
            }
        }
        let tl = std::time::Instant::now();
        if reach > 0.0 {
            let src = lit.clone();
            let fall = (-h / reach).exp() as f32;
            let passes = ((2.0 * reach / h).ceil() as usize).clamp(3, 20);
            // (Only round the beams, out to three reaches: perf.)
            let mut rb = (nx as i64, ny as i64, 0i64, 0i64);
            for sh in shafts {
                for q in [(sh.entry.0, sh.entry.1), (sh.entry.0 - sh.way.0 * 4.0 * (p.nx + p.ny) as f64 * h, sh.entry.1 - sh.way.1 * 4.0 * (p.nx + p.ny) as f64 * h)] {
                    let (i, j) = (((q.0 - p.x0) / h) as i64, ((q.1 - p.y0) / h) as i64);
                    rb = (rb.0.min(i), rb.1.min(j), rb.2.max(i), rb.3.max(j));
                }
            }
            let pad = (3.0 * reach / h).ceil() as i64 + 2;
            let (ri0, rj0, ri1, rj1) = ((rb.0 - pad).max(0) as usize, (rb.1 - pad).max(0) as usize, ((rb.2 + pad).min(nx as i64 - 1)).max(0) as usize, ((rb.3 + pad).min(ny as i64 - 1)).max(0) as usize);
            // (Spread by four sweeps across the region, one from each corner,
            // each cell taking the most of its two neighbours behind the
            // sweep, dimmed through it: the same as passing cell to cell
            // in every direction, for two passes' work, not twenty (perf,
            // 10 Dec). Cut off where twenty passes stopped, so it reaches
            // no further than before.)
            let att: Vec<f32> = (0..nx * ny)
                .into_par_iter()
                .map(|k| {
                    if p.solid[k] {
                        return 0.0;
                    }
                    // (Dimmed by the smoke in this cell, but never starved:
                    // thick smoke beside the beam must glow (both critics,
                    // round ten). Through clear air it hardly goes, so it
                    // can't wrap round the cloud and outline it.)
                    let dk = p.d[k];
                    if dk < 0.05 { fall * 0.35 } else { fall * (-(dk.min(2.5)) * h as f32 / (1.0 * reach as f32)).exp() }
                })
                .collect();
            // (How many cells each cell's light has come, to stop it where
            // twenty passes would have.)
            let mut steps: Vec<u8> = src.iter().map(|&x| if x > 0.0 { 0 } else { u8::MAX }).collect();
            let most = passes.min(250) as u8;
            let (di, dj) = (ri1 - ri0, rj1 - rj0);
            for (fwd_i, fwd_j) in [(true, true), (false, false), (false, true), (true, false)] {
                for jj in 0..=dj {
                    let j = if fwd_j { rj0 + jj } else { rj1 - jj };
                    for ii in 0..=di {
                        let i = if fwd_i { ri0 + ii } else { ri1 - ii };
                        let k = i + j * nx;
                        let a = att[k];
                        if a <= 0.0 {
                            lit[k] = 0.0;
                            continue;
                        }
                        let bi = if fwd_i { (i > ri0).then(|| k - 1) } else { (i < ri1).then(|| k + 1) };
                        let bj = if fwd_j { (j > rj0).then(|| k - nx) } else { (j < rj1).then(|| k + nx) };
                        for q in [bi, bj].into_iter().flatten() {
                            if steps[q] >= most {
                                continue;
                            }
                            let v = lit[q] * a;
                            if v > lit[k] {
                                lit[k] = v;
                                steps[k] = steps[q] + 1;
                            }
                        }
                    }
                }
            }
        }
        // (Fast in, slow out: the light never drops faster than LIT_FADE_S.)
        {
            let dt = (now - p.lit_t).clamp(0.0, 1.0) as f32;
            let keep = (-dt / LIT_FADE_S).exp();
            if p.lit_prev.len() == lit.len() {
                for (a, b) in lit.iter_mut().zip(p.lit_prev.iter()) {
                    *a = a.max(b * keep);
                }
            }
            p.lit_prev = lit.clone();
            p.lit_t = now;
        }
        // (Lightning lights the smoke only while it strikes, a short reach,
        // never held by the fade: its glow hung on as a fat second bolt:
        // art and cinematic critics, round thirteen.)
        if !flashes.is_empty() {
            let mut fl = vec![0.0f32; nx * ny];
            for &(a, bpt, k) in flashes {
                let n = ((a.0 - bpt.0).hypot(a.1 - bpt.1) / (0.5 * h)).ceil().max(1.0) as i64;
                for s in 0..=n {
                    let f = s as f64 / n as f64;
                    let q = (a.0 + (bpt.0 - a.0) * f, a.1 + (bpt.1 - a.1) * f);
                    let (i, j) = (((q.0 - p.x0) / h) as i64, ((q.1 - p.y0) / h) as i64);
                    if i >= 0 && j >= 0 && (i as usize) < nx && (j as usize) < ny {
                        let kk = i as usize + j as usize * nx;
                        fl[kk] = fl[kk].max(k * 0.6);
                    }
                }
            }
            let fall = (-h / 15.0).exp() as f32;
            for _ in 0..((20.0 / h).ceil() as usize).clamp(1, 6) {
                let prev = fl.clone();
                for j in 1..ny.saturating_sub(1) {
                    for i in 1..nx - 1 {
                        let k = i + j * nx;
                        if p.solid[k] || p.d[k] < 0.05 {
                            continue;
                        }
                        let m = prev[k - 1].max(prev[k + 1]).max(prev[k - nx]).max(prev[k + nx]);
                        fl[k] = fl[k].max(m * fall);
                    }
                }
            }
            for (a, b) in lit.iter_mut().zip(fl.iter()) {
                *a = a.max(*b);
            }
        }
        let pm = &mut *p;
        let p = &*pm;
        prof(2, tl);
        // (The smoke over each fluid cell, once a frame, not per block.)
        let over_cell: Vec<f32> = {
            let upc = (p.up.0 as f64, p.up.1 as f64);
            (0..nx * ny)
                .into_par_iter()
                .map(|k| {
                    if p.d[k] < 0.01 && p.show[k] < 0.01 {
                        return 0.0;
                    }
                    let (x, y) = (p.x0 + ((k % nx) as f64 + 0.5) * h, p.y0 + ((k / nx) as f64 + 0.5) * h);
                    [12.0, 45.0, 140.0].iter().map(|&o| ((p.at(&p.d, (x + upc.0 * o, y + upc.1 * o)) + p.at(&p.show, (x + upc.0 * o, y + upc.1 * o))) * 0.15).min(1.0)).sum::<f32>() / 3.0
                })
                .collect()
        };
        let tk = std::time::Instant::now();
        // ---- The knots, rasterised at the ground's grain, with the gas
        // that is drawn as gas.
        // (Sized by where the smoke is, not the whole grid, so the blocks
        // stay at the ground's grain and don't jump as the view moves: art
        // critic, round twelve.)
        let mut sb = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for k in &p.knots {
            let age = now - k.born;
            let e = 1.4 * 2.8 * (k.r0 * (1.0 + age / 4.0).powf(0.45) + 0.12 * k.travel);
            sb = (sb.0.min(k.p.0 - e), sb.1.min(k.p.1 - e), sb.2.max(k.p.0 + e), sb.3.max(k.p.1 + e));
        }
        for j in 0..ny {
            for i in 0..nx {
                if p.show[i + j * nx] > 0.03 {
                    let (x, y) = (p.x0 + i as f64 * h, p.y0 + j as f64 * h);
                    sb = (sb.0.min(x), sb.1.min(y), sb.2.max(x + h), sb.3.max(y + h));
                }
            }
        }
        let bb = (bb.0.max(sb.0), bb.1.max(sb.1), bb.2.min(sb.2), bb.3.min(sb.3));
        if bb.2 <= bb.0 || bb.3 <= bb.1 {
            pm.runs.clear();
            continue;
        }
        // (Always the ground's grain: no doubling mid-shot as the smoke
        // grows: art critic, round fourteen.)
        let m = g0;
        let (i0, i1) = ((bb.0 / m).floor() as i64, (bb.2 / m).ceil() as i64);
        let (j0, j1) = ((bb.1 / m).floor() as i64, (bb.3 / m).ceil() as i64);
        let (bw, bh) = ((i1 - i0 + 1) as usize, (j1 - j0 + 1) as usize);
        let up = (p.up.0 as f64, p.up.1 as f64);
        let side = (-up.1, up.0);
        // (Each knot now: where, how big, how opaque, how hot.)
        let ks: Vec<((f64, f64), f64, f32, f32, u64, (f64, f64), f64)> = p
            .knots
            .iter()
            .map(|k| {
                let age = now - k.born;
                let rr = k.r0 * (1.0 + age / 4.0).powf(0.45) + 0.12 * k.travel;
                let a = crate::look::envelope(age, k.life, 0.15, 0.5 * k.life) as f32 * (k.dust / 24.0).min(1.0);
                let hot = k.heat * (-(age / 1.6) as f32).exp();
                // (Stretched along its way, the faster the more: a knot
                // shooting up is a streak, not a ball.)
                let sp = k.vel.0.hypot(k.vel.1);
                let dir = if sp > 1e-3 { (k.vel.0 / sp, k.vel.1 / sp) } else { up };
                let stretch = 1.0 + (sp / 12.0).min(1.8);
                (k.p, rr, a, hot, k.seed, dir, stretch)
            })
            .collect();
        let mut kd = vec![0.0f32; bw * bh];
        let mut kh = vec![0.0f32; bw * bh];
        // (Each knot's mottle, in its own frame, carried with it: the
        // smoke's texture, not coordinates stretched into grain.)
        let mut kt = vec![0.0f32; bw * bh];
        let drift = now * 0.2;
        kd.par_chunks_mut(bw).zip(kh.par_chunks_mut(bw)).zip(kt.par_chunks_mut(bw)).enumerate().for_each(|(jj, ((drow, hrow), trow))| {
            let y = ((j0 + jj as i64) as f64 + 0.5) * m;
            for &(c, rr, a, hot, seed, dir, stretch) in &ks {
                let e = 1.4 * rr * stretch;
                if (y - c.1).abs() > e || a <= 0.0 {
                    continue;
                }
                let sc = 1.0 / (rr * 0.3).max(1.0);
                let (ia, ib) = ((((c.0 - e) / m).floor() as i64 - i0).max(0), (((c.0 + e) / m).ceil() as i64 - i0).min(bw as i64 - 1));
                for ii in ia..=ib {
                    let x = ((i0 + ii) as f64 + 0.5) * m;
                    let (dx, dy) = (x - c.0, y - c.1);
                    let hh = dx * up.0 + dy * up.1;
                    let sd = dx * side.0 + dy * side.1;
                    let al = dx * dir.0 + dy * dir.1;
                    let ac = -dx * dir.1 + dy * dir.0;
                    let d = (al / (rr * stretch)).hypot(ac / rr);
                    if d > 1.4 {
                        continue;
                    }
                    let (u, w) = (sd * sc, hh * sc - drift);
                    let n = value(seed, u, w);
                    let n3 = value(seed ^ 0x51DF, u * 5.3, w * 5.3 + 3.0);
                    // (The finer turns only near the edge, where they show:
                    // deep inside it is solid whatever they are; perf.)
                    let base = 1.0 + 0.55 * (n - 0.5) + 0.25 * (n3 - 0.5);
                    let edge = if d < base - 0.7 {
                        base
                    } else {
                        let n2 = value(seed ^ 0x51DE, u * 2.3 + 7.0, w * 2.3);
                        let n4 = value(seed ^ 0x51E0, u * 11.0 - 2.0, w * 11.0);
                        base + 0.35 * (n2 - 0.5) + 0.15 * (n4 - 0.5)
                    };
                    let k = (((edge - d) * 2.2).clamp(0.0, 1.0)) as f32 * a;
                    drow[ii as usize] += k;
                    trow[ii as usize] += k * (0.6 * n + 0.4 * n3) as f32;
                    hrow[ii as usize] += k * hot;
                }
            }
        });
        prof(3, tk);
        let tp = std::time::Instant::now();
        let ion_lin = { let c = ION.0[3]; [s2l(c[0]), s2l(c[1]), s2l(c[2])] };
        // (The most shown gas round each fluid cell, to pass over empty air
        // at once: most of the box round the smoke is clear; perf.)
        let gas_max: Vec<f32> = (0..nx * ny)
            .into_par_iter()
            .map(|k| {
                let (i, j) = ((k % nx) as i64, (k / nx) as i64);
                let mut m = 0.0f32;
                for dj in -1..=1 {
                    for di in -1..=1 {
                        let (ii, jj) = (i + di, j + dj);
                        if ii >= 0 && jj >= 0 && (ii as usize) < nx && (jj as usize) < ny {
                            m = m.max(p.show[ii as usize + jj as usize * nx]);
                        }
                    }
                }
                m
            })
            .collect();
        let cell = |i: i64, j: i64| -> Option<[f32; 4]> {
            let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
            let o = (j - j0) as usize * bw + (i - i0) as usize;
            let (fx, fy) = (((x - p.x0) / h) as f32, ((y - p.y0) / h) as f32);
            // (Nothing here: no knot, and too little gas round it to reach
            // the edge, whatever its churn.)
            if kd[o] < 0.03 {
                let (ci, cj) = (fx as i64, fy as i64);
                if ci < 0 || cj < 0 || ci as usize >= nx || cj as usize >= ny || gas_max[ci as usize + cj as usize * nx] < 0.06 {
                    return None;
                }
            }
            let gas = p.sample(&p.show, fx, fy, 0.0);
            let lump = p.sample(&p.lump, fx, fy, 0.5);
            let gb = (dft_sim::noise::unit(dft_sim::noise::hash(p.seed, i, j, 0xED6E)) - 0.5) as f32;
            let ph = lump as f64 * 9.0;
            // (Fine churn in the gas's own carried coordinates: phased by
            // its lumpiness it drew a diagonal grating.)
            let _ = ph;
            // (Fine churn from the knots' carried mottle, or the gas's.)
            let fine = if kd[o] > 0.05 { (kt[o] / kd[o]).clamp(0.0, 1.0) } else { lump };
            let gas_e = gas * (0.45 + 0.7 * lump + 0.4 * (fine - 0.5));
            // (The beam's channel: its path kept clear of smoke, the edge
            // torn by the gas's own texture, so the ordered beam runs
            // through a gap in the chaos: cinematic critic's challenge,
            // round eleven.)
            let mut clear = 1.0f32;
            for sh in shafts {
                let (ex, ey) = (x - sh.entry.0, y - sh.entry.1);
                if ex * sh.way.0 + ey * sh.way.1 > 0.0 {
                    continue;
                }
                let off = (ex * sh.way.1 - ey * sh.way.0).abs();
                let (lo, hi) = (0.6 * sh.w + m, 1.6 * sh.w + 4.0 * m);
                let tear = 0.35 * (fine as f64 - 0.5) * (hi - lo);
                // (Only partly clear: knots drift across the beam's path and
                // light up there: cinematic critic's challenge, round
                // fourteen.)
                clear = clear.min((((off + tear) - lo) / (hi - lo)).clamp(0.35, 1.0) as f32);
            }
            let kn = kd[o] * clear;
            // (Thinning out before the edge of its grid, torn there like its
            // other edges, never a straight wall: art and cinematic critics,
            // round fourteen.)
            let (bx, by) = ((x - p.x0) / h, (y - p.y0) / h);
            let edge_cells = bx.min(by).min(p.nx as f64 - bx).min(p.ny as f64 - by);
            let ef = ((edge_cells / (0.15 * p.nx.min(p.ny) as f64)) + 0.3 * (fine as f64 - 0.5)).clamp(0.0, 1.0) as f32;
            let dn = (kn + gas_e * clear) * ef;
            if dn + 0.05 * gb < EDGE || under(x, y) {
                return None;
            }
            // How hot (knots fresh from the mouth only), down FIRE's whole
            // ladder (white, yellow, orange, red, its smoke) into the dust,
            // block by block (art critic, round eight: white rings that
            // popped).
            let hot = (kh[o] / kn.max(0.3)) as f64;
            let g = patch(p.seed, i, j);
            let q = (1.0 - hot.min(1.0)) + 0.18 * g;
            // (Its shade from the lumpiness it carries and the block's own
            // roll, not from how thick it is: graded by thickness, each knot
            // was stepped rings, a soft disc: art critic, round nine.)
            // (Its mottle from where its gas came in, carried with it.)

            // (Its mottle: the knots' own, carried with them, or the gas's
            // carried lumpiness.)
            let tex = if kd[o] > 0.05 { (kt[o] / kd[o]).clamp(0.0, 1.0) as f64 } else { lump as f64 };
            let c = if q < 0.85 { FIRE.at(0.12 + 0.75 * q) } else { DUST.at(0.52 + (tex - 0.5) * 0.7 + (lump as f64 - 0.5) * 0.25 + g * 0.05) };
            // (The smoke over it, out to some 80 m: the sky's light gets in
            // from above, so deep inside and underneath is darker, its tops
            // lighter: volume, not an even mottle (art critic, round ten).)
            // (Out to 250 m over it, each sample capped, so it doesn't
            // saturate a few tens of metres in: art critic, round eleven;
            // with the local slope too, so the moving field still shows.)
            // (Read from the plume's own whole grid, not the blocks drawn on
            // screen: clipped to the view, its top lightened in bands
            // toward the screen's edge: art critic, round thirteen.)
            let over: f32 = p.sample(&over_cell, fx, fy, 0.0);
            // (Its steps dithered block by block, so no contour arcs.)
            let shade = ((0.22 - 0.5 * over as f64 + 0.12 * (tex - 0.5)) / 0.07 + gb as f64).round() * 0.07;
            let fz = (1.0 + shade * (0.4 + 0.6 * q.min(1.0))) as f32;
            let mut c = [(c[0] * fz).min(1.0), (c[1] * fz).min(1.0), (c[2] * fz).min(1.0)];
            // Lit by the beam (and bolts): its light field, in quarter steps,
            // dithered, as a blue cast on the smoke's own colours.
            // (Scattered by the smoke: the light the cell gets times how
            // thick the smoke is there, so thick smoke beside the beam glows
            // hardest; tinted toward ION's deeper blues, a step darker than
            // the beam itself: cinematic and art critics, round nine.)
            let bl = p.sample(&lit, fx, fy, 0.0) * (dn / 1.2).min(1.2);
            let lv = ((bl * 4.0 + g as f32 - 0.5).round().clamp(0.0, 4.0)) / 4.0;
            // (On ION's own steps, brighter than the smoke round it: light
            // reads by value, not only colour (cinematic critic, round ten);
            // its first step dithered with the smoke's own colour.)
            if lv > 0.0 {
                // (Mixed in among the smoke's own blocks, more of them the
                // brighter: a quarter, a half, three quarters, then all.)
                // (The ION step nearest the smoke's own shade, a step
                // brighter: its shade kept; which blocks, by its carried
                // texture, so the speckle travels with it.)
                // (A ladder of its own (art critic's challenge, round
                // twelve): the light level picks the step, the block's own
                // carried texture moves it a step up or down; nothing is
                // chosen by chance each frame, so it can't twinkle.)
                let nudge = if tex > 0.62 { 1 } else if tex < 0.38 { -1 } else { 0 };
                let stepi = ((lv * 4.0).round() as i32 + nudge).clamp(0, 4);
                // (Added to the smoke's own colour, a step at a time, as all
                // smoke catches light: its texture and shading kept, the
                // lowest step never darker than the smoke, the brightest
                // still a step under the beam and the bolts: art critic,
                // round thirteen.)
                if stepi > 0 {
                    let k = 0.45 * stepi as f32;
                    let oc = [l2s(s2l(c[0]) + ion_lin[0] * k), l2s(s2l(c[1]) + ion_lin[1] * k), l2s(s2l(c[2]) + ion_lin[2] * k)];
                    let cap = ION.0[2];
                    c = [oc[0].min(cap[0]).max(c[0]), oc[1].min(cap[1]).max(c[1]), oc[2].min(cap[2]).max(c[2])];
                }
            }
            if let Some(lf) = &light {
                let lt = lf.at_smooth(x, y);
                let top = lt[0].max(lt[1]).max(lt[2]);
                if top > 0.004 {
                    // (The same catch as every other smoke's.)
                    let cap = crate::look::SMOKE_CAP;
                    let lev = ((top * crate::look::SMOKE_CATCH * dn.min(1.0) / cap * 4.0 + g as f32 - 0.5).round().clamp(0.0, 4.0)) / 4.0;
                    let k = lev * cap / top;
                    c = [l2s(s2l(c[0]) + lt[0] * k), l2s(s2l(c[1]) + lt[1] * k), l2s(s2l(c[2]) + lt[2] * k)];
                }
            }
            // (Its opacity from its thickness torn by fine churn, so the steps
            // don't ring each knot.)
            let dn_e = dn * (0.7 + 0.6 * fine) + 0.12 * gb;
            let a = if dn_e < 0.25 { 0.5 } else if dn_e < 0.45 { 0.75 } else { 1.0 };
            Some([c[0], c[1], c[2], alpha_dither(a, gb as f64)])
        };
        let runs = crate::look::paint_runs(j0, j1, |_| [(i0, i1), (0, -1)], cell);
        prof(4, tp);
        let tq = std::time::Instant::now();
        pm.runs = runs;
        crate::look::put_runs(v, m, &pm.runs);
        prof(5, tq);
    }
    if std::env::var("DFT_PLUMEPROF").is_ok() && { static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 60 == 59 } {
        let v: Vec<f64> = PROF.iter().map(|a| a.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e6).collect();
        eprintln!("plumeprof walls {:.1} step {:.1} light {:.1} knots {:.1} paint {:.1} put {:.1} ms (per 60 frames)", v[0], v[1], v[2], v[3], v[4], v[5]);
    }
}
