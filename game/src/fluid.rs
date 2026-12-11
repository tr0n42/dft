//! The game's one fluid core (10 Dec: "finalize the fluid systems first
//! before putting them back into other systems", Benjamin, 9 Dec). A grid
//! of cells over a patch of the world, the world's solid cells its walls,
//! and the steps every fluid here takes on it: sampled between cells,
//! carried along its own wind (traced back along it), spread into the air
//! round it, curled (vorticity confinement), and turned aside by the
//! ground. The crater surges (flow.rs) and the plumes (plume.rs) are both
//! this; each adds its own forces and draws itself its own way.
use rayon::prelude::*;

/// A fluid's grid: its corner (world m), its cell size (m), its size in
/// cells, which cells are solid ground, and up (away from the body's
/// middle) at each cell.
#[derive(Clone)]
pub struct Grid {
    pub x0: f64,
    pub y0: f64,
    pub h: f64,
    pub nx: usize,
    pub ny: usize,
    pub solid: Vec<bool>,
    pub up: Vec<(f32, f32)>,
}

impl Grid {
    /// A grid over the box (x0, y0)-(x1, y1): `cells` along its longer
    /// side, each a whole number of metres and at least `min_h`, its corner
    /// on a whole number of cells.
    pub fn new(x0: f64, y0: f64, x1: f64, y1: f64, cells: f64, min_h: f64) -> Grid {
        let h = ((x1 - x0).max(y1 - y0) / cells).ceil().max(min_h);
        let (x0, y0) = ((x0 / h).floor() * h, (y0 / h).floor() * h);
        let nx = ((x1 - x0) / h).ceil() as usize + 1;
        let ny = ((y1 - y0) / h).ceil() as usize + 1;
        let mut up = Vec::with_capacity(nx * ny);
        for j in 0..ny {
            for i in 0..nx {
                let (x, y) = (x0 + (i as f64 + 0.5) * h, y0 + (j as f64 + 0.5) * h);
                let d = x.hypot(y).max(1.0);
                up.push(((x / d) as f32, (y / d) as f32));
            }
        }
        Grid { x0, y0, h, nx, ny, solid: vec![false; nx * ny], up }
    }

    pub fn n(&self) -> usize {
        self.nx * self.ny
    }

    /// A field's value at (fx, fy) in cells (a cell's middle at +0.5),
    /// between the four cells round it: nothing outside the grid, `own` for
    /// a solid cell (what the cell being worked out holds, so a fluid beside
    /// the ground isn't thinned by it; 0 for its wind).
    pub fn sample(&self, f: &[f32], fx: f32, fy: f32, own: f32) -> f32 {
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

    /// A field's value at a world point, between cells.
    pub fn at(&self, f: &[f32], p: (f64, f64)) -> f32 {
        self.sample(f, ((p.0 - self.x0) / self.h) as f32, ((p.1 - self.y0) / self.h) as f32, 0.0)
    }

    /// Its walls: which cells are solid ground, as `open` has it: those
    /// mostly ground, three of four places in them. (Until 9 Dec judged by
    /// the world's cell at the middle alone: a cell mostly air with its
    /// middle in the hillside held no dust, a sky gap the cell's size along
    /// every face; the critics.) Then `fields` are emptied in the walls.
    pub fn walls(&mut self, open: &(dyn Fn(i64, i64) -> bool + Sync), fields: &mut [&mut Vec<f32>]) {
        let ny = self.ny;
        self.walls_rows(open, fields, 0, ny);
    }

    /// The walls of rows `j0..j1` only (the same test): a fluid's walls
    /// asked of the ground all at once, every half second, was a 7 ms frame
    /// in a 10 Mt blast seen close in; a slice a step spreads it
    /// (performance sub-milestone, 10 Dec).
    pub fn walls_rows(&mut self, open: &(dyn Fn(i64, i64) -> bool + Sync), fields: &mut [&mut Vec<f32>], j0: usize, j1: usize) {
        let (nx, ny, x0, y0, h) = (self.nx, self.ny, self.x0, self.y0, self.h);
        let (j0, j1) = (j0.min(ny), j1.min(ny));
        if self.solid.len() != nx * ny {
            self.solid = vec![false; nx * ny];
        }
        let part: Vec<bool> = crate::sim::on_draw_pool(|| {
            (j0 * nx..j1 * nx)
                .into_par_iter()
                .map(|k| {
                    let (i, j) = (k % nx, k / nx);
                    [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
                        .iter()
                        .filter(|(a, b)| !open((x0 + (i as f64 + a) * h).floor() as i64, (y0 + (j as f64 + b) * h).floor() as i64))
                        .count()
                        >= 3
                })
                .collect()
        });
        self.solid[j0 * nx..j1 * nx].copy_from_slice(&part);
        for f in fields.iter_mut() {
            for (x, &s) in f[j0 * nx..j1 * nx].iter_mut().zip(part.iter()) {
                if s {
                    *x = 0.0;
                }
            }
        }
    }

    /// No wind into the ground beside a cell: it runs along it.
    pub fn stop_at_walls(&self, u: &mut [f32], v: &mut [f32]) {
        let (nx, ny) = (self.nx, self.ny);
        for j in 0..ny {
            for i in 0..nx {
                let k = i + j * nx;
                if self.solid[k] {
                    continue;
                }
                if i + 1 < nx && self.solid[k + 1] && u[k] > 0.0 || i > 0 && self.solid[k - 1] && u[k] < 0.0 {
                    u[k] = 0.0;
                }
                if j + 1 < ny && self.solid[k + nx] && v[k] > 0.0 || j > 0 && self.solid[k - nx] && v[k] < 0.0 {
                    v[k] = 0.0;
                }
            }
        }
    }

    /// Fields carried along the wind (u, v) for `dt` s, traced back along
    /// it, once a cell for all of them. Each `(field, own, keep)`: `own`, a
    /// solid cell it reads counts as what the cell being worked out holds
    /// (else as nothing: its wind); in the walls nothing, or (`keep`) what
    /// was there.
    pub fn advect_all(&self, fields: &[(&[f32], bool, bool)], u: &[f32], v: &[f32], dt: f32) -> Vec<Vec<f32>> {
        let (nx, h) = (self.nx, self.h as f32);
        let nf = fields.len();
        let mut flat = vec![0.0f32; self.n() * nf];
        crate::sim::on_draw_pool(|| {
            flat.par_chunks_mut(nx * nf).enumerate().for_each(|(j, row)| {
                for i in 0..nx {
                    let k = i + j * nx;
                    if self.solid[k] {
                        for (q, &(f, _, keep)) in fields.iter().enumerate() {
                            if keep {
                                row[q * nx + i] = f[k];
                            }
                        }
                        continue;
                    }
                    let (fx, fy) = ((i as f32 + 0.5) - u[k] * dt / h, (j as f32 + 0.5) - v[k] * dt / h);
                    for (q, &(f, own, _)) in fields.iter().enumerate() {
                        row[q * nx + i] = self.sample(f, fx, fy, if own { f[k] } else { 0.0 });
                    }
                }
            })
        });
        // (Rows of all the fields interleaved above; laid out field by field.)
        let mut out: Vec<Vec<f32>> = (0..nf).map(|_| vec![0.0f32; self.n()]).collect();
        for j in 0..self.ny {
            for (q, o) in out.iter_mut().enumerate() {
                let src = &flat[j * nx * nf + q * nx..j * nx * nf + (q + 1) * nx];
                o[j * nx..(j + 1) * nx].copy_from_slice(src);
            }
        }
        out
    }

    /// A lumpiness carried with a fluid: where it has hardly any left
    /// (`d`, already carried), the old lumpiness is left be.
    pub fn keep_where_thin(&self, carried: &mut [f32], old: &[f32], d: &[f32]) {
        for k in 0..self.n() {
            if !self.solid[k] && d[k] <= 1e-3 {
                carried[k] = old[k];
            }
        }
    }

    /// `src` spread a little into the cells round it (`dm` of the
    /// difference a step, at most 0.2); not into or out of the walls.
    pub fn spread(&self, src: &[f32], dm: f32) -> Vec<f32> {
        let (nx, ny) = (self.nx, self.ny);
        let solid = &self.solid;
        let mut out = src.to_vec();
        crate::sim::on_draw_pool(|| {
            out.par_chunks_mut(nx).enumerate().for_each(|(j, row)| {
                if j == 0 || j + 1 >= ny {
                    return;
                }
                for i in 1..nx.saturating_sub(1) {
                    let k = i + j * nx;
                    if solid[k] {
                        continue;
                    }
                    let n = |kk: usize| if solid[kk] { src[k] } else { src[kk] };
                    row[i] = src[k] + dm * (n(k - 1) + n(k + 1) + n(k - nx) + n(k + nx) - 4.0 * src[k]);
                }
            })
        });
        out
    }

    /// Curling: the spin the grid would smear out, put back (vorticity
    /// confinement, `curl` in cells), where there is fluid (`d`).
    pub fn confine(&self, u: &mut [f32], v: &mut [f32], d: &[f32], curl: f32, dt: f32) {
        let (nx, ny, h) = (self.nx, self.ny, self.h as f32);
        let solid = &self.solid;
        let (w, f): (Vec<f32>, Vec<(f32, f32)>) = {
            let (uu, vv) = (&*u, &*v);
            let w: Vec<f32> = (0..nx * ny)
                .into_par_iter()
                .map(|k| {
                    let (i, j) = (k % nx, k / nx);
                    if i == 0 || j == 0 || i + 1 >= nx || j + 1 >= ny || solid[k] {
                        return 0.0;
                    }
                    (vv[k + 1] - vv[k - 1] - uu[k + nx] + uu[k - nx]) * 0.5 / h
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
                    (curl * h * nyv * w[k], -curl * h * nxv * w[k])
                })
                .collect();
            (w, f)
        };
        let _ = w;
        u.par_iter_mut().zip(v.par_iter_mut()).zip(f.par_iter()).for_each(|((u, v), &(fx, fy))| {
            *u += fx * dt;
            *v += fy * dt;
        });
    }

    /// Made incompressible: the wind's divergence taken out by a pressure
    /// solved over `iters` Jacobi passes (collocated, walls closed), so air
    /// pushed one way returns round the sides and a rising cloud draws air
    /// in under it and rolls of itself (the accuracy critic, 10 Dec: "the
    /// fluid core isn't incompressible").
    pub fn project(&self, u: &mut [f32], v: &mut [f32], iters: usize) {
        let (nx, ny, h) = (self.nx, self.ny, self.h as f32);
        let n = nx * ny;
        let solid = &self.solid;
        let at = |f: &[f32], k: usize, kk: usize| if solid[kk] { 0.0 } else { f[kk] } + 0.0 * f[k];
        let div: Vec<f32> = {
            let (uu, vv) = (&*u, &*v);
            (0..n)
                .into_par_iter()
                .map(|k| {
                    let (i, j) = (k % nx, k / nx);
                    if solid[k] || i == 0 || j == 0 || i + 1 >= nx || j + 1 >= ny {
                        return 0.0;
                    }
                    ((at(uu, k, k + 1) - at(uu, k, k - 1)) + (at(vv, k, k + nx) - at(vv, k, k - nx))) * 0.5 / h
                })
                .collect()
        };
        let mut p = vec![0.0f32; n];
        let mut q = vec![0.0f32; n];
        for _ in 0..iters {
            {
                let pp = &p;
                q.par_chunks_mut(nx).enumerate().for_each(|(j, row)| {
                    if j == 0 || j + 1 >= ny {
                        return;
                    }
                    for i in 1..nx - 1 {
                        let k = i + j * nx;
                        if solid[k] {
                            row[i] = 0.0;
                            continue;
                        }
                        // (Walls: no flow through, the pressure there its
                        // neighbour's own.)
                        let nb = |kk: usize| if solid[kk] { pp[k] } else { pp[kk] };
                        row[i] = (nb(k - 1) + nb(k + 1) + nb(k - nx) + nb(k + nx) - div[k] * h * h) * 0.25;
                    }
                });
            }
            std::mem::swap(&mut p, &mut q);
        }
        let pp = &p;
        u.par_chunks_mut(nx).zip(v.par_chunks_mut(nx)).enumerate().for_each(|(j, (ru, rv))| {
            if j == 0 || j + 1 >= ny {
                return;
            }
            for i in 1..nx - 1 {
                let k = i + j * nx;
                if solid[k] {
                    continue;
                }
                let nb = |kk: usize| if solid[kk] { pp[k] } else { pp[kk] };
                ru[i] -= (nb(k + 1) - nb(k - 1)) * 0.5 / h;
                rv[i] -= (nb(k + nx) - nb(k - nx)) * 0.5 / h;
            }
        });
    }
}

/// How far behind the game's clock the fluids are (s, the most this second)
/// and how often one gave up time (far behind, starting again from now):
/// [plumes, the air blast's dust]. Logged each second (log.rs) and in the
/// stress bench, so a fluid stepped off the frame is never late unseen
/// (the accuracy and performance critics, 11 Dec).
static LAG_US: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];
static RESETS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

pub fn note_lag(kind: usize, behind_s: f64) {
    LAG_US[kind].fetch_max((behind_s.max(0.0) * 1e6) as u64, std::sync::atomic::Ordering::Relaxed);
}

pub fn note_reset(kind: usize) {
    RESETS[kind].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// This second's lags (s) and give-ups, cleared.
pub fn take_lag() -> ([f64; 2], [u64; 2]) {
    let l = [0, 1].map(|k| LAG_US[k].swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e6);
    let r = [0, 1].map(|k| RESETS[k].swap(0, std::sync::atomic::Ordering::Relaxed));
    (l, r)
}
