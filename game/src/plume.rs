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
const STEP_S: f64 = 1.0 / 30.0;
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
    solid: Vec<bool>,
    walls_t: f64,
    t: f64,
    /// When it was last fed (game s): forgotten a while after.
    fed_t: f64,
    seed: u64,
    /// How much heavier its dust is than at first (1; up to 3 as it settles
    /// out after the beam ends).
    settle: f32,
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
        Plume { x0, y0, h, nx, ny, up: (up.0 as f32, up.1 as f32), u: vec![0.0; n], v: vec![0.0; n], d: vec![0.0; n], heat: vec![0.0; n], glow: vec![0.0; n], lump: vec![0.5; n], solid: vec![false; n], walls_t: f64::NEG_INFINITY, t: now, fed_t: now, seed, settle: 1.0 }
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
                let w = (q * q * (3.0 - 2.0 * q)) as f32;
                self.d[k] += s.dust * w;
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
                    continue;
                }
                let sp = vel.0.hypot(vel.1).max(1e-6);
                let (px, py) = (-vel.1 / sp, vel.0 / sp);
                let sg = if ex * px + ey * py >= 0.0 { 1.0 } else { -1.0 };
                let f = (q * 6.0 * dt).min(1.0);
                self.u[k] += ((0.35 * px * sg * sp) as f32 - self.u[k]) * f;
                self.v[k] += ((0.35 * py * sg * sp) as f32 - self.v[k]) * f;
                self.d[k] *= 1.0 - 0.8 * f;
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
        self.u = nu;
        self.v = nv;
        self.lump = nl;
    }
}

/// Pours `sources` into beam `id`'s plume (made round `mouth`, `reach` m
/// either side, if it isn't there yet) and has `stirs` (chunks: where, their
/// speed, their radius) shove it; steps it to the game's clock `now`.
pub fn feed(id: u64, mouth: (f64, f64), reach: f64, now: f64, sources: &[Source], stirs: &[((f64, f64), (f64, f64), f64)], settle: f32, open: &(dyn Fn(i64, i64) -> bool + Sync)) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    ps.retain(|_, p| now - p.fed_t < 60.0 && now >= p.t - 1.0);
    let p = ps.entry(id).or_insert_with(|| Plume::new(id, mouth, reach, now));
    p.settle = settle;
    if !sources.is_empty() {
        p.fed_t = now;
    }
    if now - p.t > 0.5 {
        p.t = now - 0.5;
    }
    let mut first = true;
    while now - p.t > 1e-6 {
        if now - p.walls_t > 0.1 || p.walls_t > now {
            p.walls(open);
            p.walls_t = now;
        }
        let dt = (now - p.t).min(STEP_S) as f32;
        if first {
            for s in sources {
                p.inject(s);
            }
            first = false;
        }
        for &(at, vel, r) in stirs {
            p.stir(at, vel, r, dt);
        }
        p.step(dt);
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

/// Paints every plume, lit by `shafts`, cut off by the ground (`under`).
pub fn draw(v: &View, grid: f64, under: &(dyn Fn(f64, f64) -> bool + Sync), shafts: &[Shaft]) {
    let ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    let light = crate::fx::LIGHT.lock().unwrap().clone();
    let (l, b, r, t) = v.bounds();
    for p in ps.values() {
        let (px1, py1) = (p.x0 + p.nx as f64 * p.h, p.y0 + p.ny as f64 * p.h);
        let bb = (p.x0.max(l), p.y0.max(b), px1.min(r), py1.min(t));
        if bb.2 <= bb.0 || bb.3 <= bb.1 {
            continue;
        }
        let g0 = grid.max(1.0);
        let mut m = g0;
        let cells = (bb.2 - bb.0) * (bb.3 - bb.1) / (m * m);
        if cells > 700_000.0 {
            m = ((m * (cells / 700_000.0).sqrt()) / g0).ceil() * g0;
        }
        let (i0, i1) = ((bb.0 / m).floor() as i64, (bb.2 / m).ceil() as i64);
        let (j0, j1) = ((bb.1 / m).floor() as i64, (bb.3 / m).ceil() as i64);
        let up = (p.up.0 as f64, p.up.1 as f64);
        let cell = |i: i64, j: i64| -> Option<[f32; 4]> {
            let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
            let (fx, fy) = (((x - p.x0) / p.h) as f32, ((y - p.y0) / p.h) as f32);
            let dn = p.sample(&p.d, fx, fy, 0.0);
            if dn < 0.5 * EDGE {
                return None;
            }
            let lump = p.sample(&p.lump, fx, fy, 0.5);
            // (A block's own roll, for dithering block by block.)
            let gb = (dft_sim::noise::unit(dft_sim::noise::hash(p.seed, i, j, 0xED6E)) - 0.5) as f32;
            // Its thickness, torn by the lumpiness it carries, and by a fine
            // churn down to a few blocks whose pattern is keyed to that
            // lumpiness, so it moves with the gas (explosion rules §2: churn
            // to about three blocks).
            let ph = lump as f64 * 9.0;
            let fine = value(p.seed ^ 0xC4A2, x / (3.0 * m) + ph, y / (3.0 * m) - ph) as f32;
            let fine2 = value(p.seed ^ 0xC4A3, x / (7.0 * m) - ph, y / (7.0 * m) + ph) as f32;
            let dn_e = dn * (0.45 + 0.7 * lump + 0.35 * (fine2 - 0.5) + 0.25 * (fine - 0.5)) + 0.04 * gb;
            if dn_e < EDGE || under(x, y) {
                return None;
            }
            // How hot: its heat per dust, where there is enough dust to say
            // (thin edges read as cooled, not as a rim of fire).
            // (How hot: heat per dust, read only where there is dust enough
            // to say, so thin edges are cooled, not a rim of fire.)
            let hq = (p.sample(&p.glow, fx, fy, 0.0) / dn.max(0.6)) as f64;
            let g = patch(p.seed, i, j);
            // Hot: FIRE (only fresh out of the mouth); cooled: the rock's
            // dust, darker where thicker.
            // (Only where thick, too: thin glowing wisps read as letters.)
            let cool = if dn < 0.8 { 1.0 } else { (1.0 - (hq - 0.7) / 0.6).clamp(0.0, 1.0) };
            // (Hot gas in FIRE's light steps only, never its reds; the line
            // to dust dithered block by block, so no outline: art critic.)
            let c = if cool + 0.25 * (gb as f64) < 0.3 {
                FIRE.at(0.1 + 0.35 * cool / 0.3 + (lump as f64 - 0.5) * 0.2 + g * 0.08)
            } else {
                DUST.at(0.3 + 0.3 * (dn as f64 / 3.0).min(1.0) + (lump as f64 - 0.5) * 0.5 + g * 0.12)
            };
            // Lit from above: thinner over it, a step lighter; thinner under
            // it, a step darker.
            let hs = 1.5 * p.h;
            let above = p.at(&p.d, (x + up.0 * hs, y + up.1 * hs));
            let below = p.at(&p.d, (x - up.0 * hs, y - up.1 * hs));
            let slope = (below - above) / dn.max(0.05);
            let step = if slope > 0.35 { 0.18 } else if slope < -0.35 { -0.22 } else { 0.0 };
            let fz = (1.0 + step * (0.4 + 0.6 * cool)) as f32;
            let mut c = [(c[0] * fz).min(1.0), (c[1] * fz).min(1.0), (c[2] * fz).min(1.0)];
            // Lit by the beams through it.
            let mut bl = 0.0f64;
            for sh in shafts {
                let (ex, ey) = (x - sh.entry.0, y - sh.entry.1);
                if ex * sh.way.0 + ey * sh.way.1 > 0.0 {
                    continue;
                }
                let off = ex * sh.way.1 - ey * sh.way.0;
                let past = (off.abs() - 0.5 * sh.w).max(0.0);
                // (Reaching some way at any width: at 6 m it died within
                // 64 m and read as a fatter beam: cinematic critic.)
                let reach = (4.0 * sh.w + 40.0).max(140.0);
                if past > 4.0 * reach {
                    continue;
                }
                let n = ((past / p.h).ceil() as i64).clamp(0, 60);
                let st = if n > 0 { past / n as f64 } else { 0.0 };
                let (tx, ty) = (-sh.way.1 * off.signum(), sh.way.0 * off.signum());
                let mut tau = 0.0f64;
                for k in 1..n {
                    tau += p.at(&p.d, (x - tx * st * k as f64, y - ty * st * k as f64)) as f64 * st;
                }
                bl = bl.max(sh.k * (-past / reach).exp() * (-tau / (2.5 * sh.w + 25.0).max(70.0)).exp());
            }
            let lv = ((bl as f32 * 4.0 + g as f32).round().clamp(0.0, 4.0)) / 4.0;
            if lv > 0.0 {
                let ion = ION.0[2];
                let li = bevy::prelude::Color::srgb(ion[0], ion[1], ion[2]).to_linear();
                let lc = bevy::prelude::Color::srgb(c[0], c[1], c[2]).to_linear();
                let k = 0.55 * lv;
                let oc = bevy::prelude::Color::linear_rgb(lc.red + li.red * k, lc.green + li.green * k, lc.blue + li.blue * k).to_srgba();
                c = [oc.red.clamp(0.0, 1.0), oc.green.clamp(0.0, 1.0), oc.blue.clamp(0.0, 1.0)];
            } else if let Some(lf) = &light {
                let lt = lf.at_smooth(x, y);
                let top = lt[0].max(lt[1]).max(lt[2]);
                if top > 0.004 {
                    // (A third of the cap: dozens of glowing chunks fly through
                    // it, and at the full catch it read as fire.)
                    let cap = crate::look::SMOKE_CAP / 3.0;
                    let lev = ((top * crate::look::SMOKE_CATCH * dn.min(1.0) * cool as f32 / cap * 4.0 + g as f32).round().clamp(0.0, 4.0)) / 4.0;
                    let k = lev * cap / top;
                    let lc = bevy::prelude::Color::srgb(c[0], c[1], c[2]).to_linear();
                    let oc = bevy::prelude::Color::linear_rgb(lc.red + lt[0] * k, lc.green + lt[1] * k, lc.blue + lt[2] * k).to_srgba();
                    c = [oc.red.clamp(0.0, 1.0), oc.green.clamp(0.0, 1.0), oc.blue.clamp(0.0, 1.0)];
                }
            }
            let a = if dn_e < 0.3 { 0.5 } else if dn_e < 0.55 { 0.75 } else { 1.0 };
            Some([c[0], c[1], c[2], alpha_dither(a, gb as f64)])
        };
        crate::look::paint_rows(v, m, j0, j1, |_| [(i0, i1), (0, -1)], cell);
    }
}
