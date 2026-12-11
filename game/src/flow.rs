//! Dust that flows over the ground (Benjamin, 4 Dec: plumes "acting like
//! sprites that rotate by small amounts instead of flooding over terrain
//! like they should"). A crater's base surge is a small fluid on a grid of
//! its own round the crater, the world's solid cells its walls: the dust
//! comes out of the crater's mouth heavy and moving fast, and flows out
//! along the ground under its own weight, banking against slopes, pouring
//! down into hollows and over rims, lifting where it is hot, slowing and
//! settling out. So it takes the ground's shape because the ground stops
//! it, not because a shape was laid on it.
//!
//! The grid is fixed for the surge's life (where, how fine), so nothing
//! about how it is drawn jumps as it grows; it runs by the game's clock
//! (paused, it stops; faster, it keeps up), in steps of at most 1/30 s.
//! Its detail is carried with the dust (a lumpiness picked up where it
//! comes out), so it moves with the flow instead of the flow sliding under
//! a fixed pattern.
//!
//! A simple fluid: carried along by its own wind, thick dust pushing out
//! towards thin under its weight (a heavy current, as water spreads), its
//! heat lifting it, the ground turning it aside; wind, dust, heat and
//! lumpiness on cells a few metres across.
use crate::look::{alpha_dither, grid_m, patch, Palette};
use crate::view::View;
use dft_sim::noise::value;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// Cells along the grid's longer side.
const CELLS: f64 = 200.0;
/// How hard its weight pulls dust down (m/s^2 at a density of 1) and its
/// heat lifts it (m/s^2 at a heat of 1).
const WEIGHT: f32 = 3.0;
const LIFT: f32 = 9.0;
/// How quickly its wind dies (a share a second) and its heat goes.
const DRAG: f32 = 0.35;
const DRAG_UP: f32 = 1.5;
const COOL_S: f32 = 4.0;
/// The longest step (game s).
const STEP_S: f64 = 1.0 / 30.0;
/// Under the fluid smoke: its one step (game s), never lengthened, and at
/// most FLUID_STEPS_MOST of them a frame: further behind, it is shown late
/// (and the lateness logged: fluid::note_lag), never stepped coarser. (Its
/// picture holds every other frame, which the art and cinematic critics
/// asked to end, 11 Dec; at 60 steps a second, painted off the frame, a
/// 10 Mt blast seen close in missed 8 to 12 of the screen's refreshes in 30
/// s, against 0 to 3 at 30: kept at 30 until the fluids are drawn on the
/// graphics card.)
const FLUID_STEP_S: f64 = 1.0 / 30.0;
const FLUID_STEPS_MOST: usize = 4;

/// A crater's base surge, as the simulation tells it (see swarm::Surge).
#[derive(Clone, Copy)]
pub struct Surge {
    pub key: u64,
    /// The ground over the charge (world m), when it sets out (game s), how
    /// far it gets (m), how quickly it slows (s), how long it is seen (s).
    pub at: (f64, f64),
    pub t0: f64,
    pub reach: f64,
    pub tau: f64,
    pub life: f64,
    /// The crater's half width (m) and whether it is a nuclear charge's.
    pub half: f64,
    pub nuclear: bool,
    /// An air blast's dust (0 for a crater's base surge): the ground's dust
    /// raised where its front passes, running out along the ground at this
    /// speed (m/s) once weak, to `reach`, and blown on out with it; and its
    /// front, faster close in (the simulation's: see `AirFront`).
    pub ring_mps: f64,
    pub front: dft_sim::swarm::AirFront,
}

struct Field {
    s: Surge,
    /// Its grid (fluid.rs): where, how fine, its walls, up at each cell.
    g: crate::fluid::Grid,
    u: Vec<f32>,
    v: Vec<f32>,
    d: Vec<f32>,
    heat: Vec<f32>,
    lump: Vec<f32>,
    /// When its walls were last looked up, and it last stepped (game s).
    walls_t: f64,
    /// The next row its walls are found from, under the fluid smoke.
    walls_row: usize,
    t: f64,
    /// With the fluid smoke on, its last picture (runs of blocks) and what
    /// it was painted for (time, block, blocks spanned, fade and fireball,
    /// rounded), sent again while they hold: its picture changes only when
    /// it steps. (Painted afresh every frame, a 10 Mt air blast's dust seen
    /// close in was 6.5 ms a frame; performance sub-milestone, 10 Dec.)
    runs: Vec<crate::look::BlockRun>,
    runs_key: (f64, f64, i64, i64, i64, i64, i64, i64),
    runs_ver: u64,
    recs: (u64, Vec<[u32; 4]>),
    /// A new picture being painted off the frame (`JOB_OPEN`).
    painting: bool,
    /// Drawn on the graphics card (`fluid_gpu`, 11 Dec): its last picture
    /// and what it was painted for, as `runs` and `runs_key`.
    pic: Option<std::sync::Arc<crate::fluidpic::Picture>>,
    pic_key: Key,
}

static FIELDS: LazyLock<Mutex<HashMap<u64, Field>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Whether a place is open (the effects' `open`), askable off the frame:
/// set each frame by the effects' drawing (drones.rs) from the game's copy
/// of the world, the body and the falling ground, which it holds.
type JobOpen = std::sync::Arc<dyn Fn(i64, i64) -> bool + Send + Sync>;
static JOB_OPEN: Mutex<Option<JobOpen>> = Mutex::new(None);

pub fn set_job_open(f: JobOpen) {
    *JOB_OPEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(f);
}

/// Pictures painted off the frame, by field: what for, and its runs.
type Key = (f64, f64, i64, i64, i64, i64, i64, i64);
static DONE: LazyLock<Mutex<HashMap<u64, (Key, Vec<crate::look::BlockRun>)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// And pictures for the graphics card (`fluid_gpu`).
static DONE_PIC: LazyLock<Mutex<HashMap<u64, (Key, std::sync::Arc<crate::fluidpic::Picture>)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

impl Field {
    /// What painting it takes, copied (not its picture).
    fn snap(&self) -> Field {
        Field { s: self.s, g: self.g.clone(), u: Vec::new(), v: Vec::new(), d: self.d.clone(), heat: self.heat.clone(), lump: self.lump.clone(), walls_t: self.walls_t, walls_row: 0, t: self.t, runs: Vec::new(), runs_key: self.runs_key, runs_ver: 0, recs: (u64::MAX, Vec::new()), painting: false, pic: None, pic_key: self.pic_key }
    }

    /// Its wind now, for its picture on the graphics card.
    fn wind(&self) -> crate::fluidpic::Wind {
        crate::fluidpic::Wind { x0: self.g.x0, y0: self.g.y0, h: self.g.h, nx: self.g.nx, ny: self.g.ny, uv: self.u.iter().zip(&self.v).map(|(&u, &v)| [u, v]).collect() }
    }

    fn new(s: Surge) -> Field {
        // Round the crater: out to its reach and a little more either way,
        // up to well over its tallest, down into the crater.
        let r = s.reach + s.half;
        let rr = s.at.0.hypot(s.at.1).max(1.0);
        let up = (s.at.0 / rr, s.at.1 / rr);
        let side = (-up.1, up.0);
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        // (An air blast's dust: a low band over the ground, a tenth of its
        // reach tall. As tall as a crater's surge's box, it rose into a haze
        // over the whole sky; 7 Dec.)
        let (lo, hi) = if s.ring_mps > 0.0 { (-0.1 * r, 0.035 * r + 30.0) } else { (-0.35 * r, 0.75 * r) };
        for (a, z) in [(-1.15 * r, lo), (1.15 * r, lo), (-1.15 * r, hi), (1.15 * r, hi)] {
            let p = (s.at.0 + side.0 * a + up.0 * z, s.at.1 + side.1 * a + up.1 * z);
            (x0, y0, x1, y1) = (x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1));
        }
        let g = crate::fluid::Grid::new(x0, y0, x1, y1, CELLS, 1.0);
        let n = g.n();
        Field { s, g, u: vec![0.0; n], v: vec![0.0; n], d: vec![0.0; n], heat: vec![0.0; n], lump: vec![0.5; n], walls_t: f64::NEG_INFINITY, walls_row: 0, t: s.t0, runs: Vec::new(), runs_key: (f64::NAN, 0.0, 0, 0, 0, 0, 0, 0), runs_ver: 0, recs: (u64::MAX, Vec::new()), painting: false, pic: None, pic_key: (f64::NAN, 0.0, 0, 0, 0, 0, 0, 0) }
    }

    /// A field's value at (fx, fy) in cells, between cells; nothing in
    /// the walls.
    fn sample(&self, f: &[f32], fx: f32, fy: f32) -> f32 {
        self.g.sample(f, fx, fy, 0.0)
    }

    /// Like `sample`, but a solid cell counts as `own` (what the cell being
    /// worked out holds): dust beside the ground isn't thinned by it.
    fn sample_own(&self, f: &[f32], fx: f32, fy: f32, own: f32) -> f32 {
        self.g.sample(f, fx, fy, own)
    }

    /// Its walls (looked up ten times a second): see fluid.rs.
    fn walls(&mut self, open: &(dyn Fn(i64, i64) -> bool + Sync)) {
        self.g.walls(open, &mut [&mut self.u, &mut self.v, &mut self.d, &mut self.heat]);
    }

    fn walls_rows(&mut self, open: &(dyn Fn(i64, i64) -> bool + Sync), j0: usize, j1: usize) {
        self.g.walls_rows(open, &mut [&mut self.u, &mut self.v, &mut self.d, &mut self.heat], j0, j1);
    }

    fn step(&mut self, dt: f32) {
        crate::sim::on_draw_pool(|| self.step_par(dt));
    }

    /// One step, on all the drawing threads, row by row.
    fn step_par(&mut self, dt: f32) {
        use rayon::prelude::*;
        let (nx, ny, h) = (self.g.nx, self.g.ny, self.g.h as f32);
        let s = self.s;
        let age = (self.t - s.t0) as f32;
        let (x0, y0, hh, t) = (self.g.x0, self.g.y0, self.g.h, self.t);
        // Out of the crater's mouth: while it pours out (most of it in its
        // first moments), dust heavy with rock, hot for a nuclear charge's,
        // driven out over its rim either way along the ground, a little up.
        let pour = (0.8 * s.tau as f32).max(0.5);
        // An air blast's dust: raised off the ground at its front as it
        // passes, thrown on out and up with its wind. (Until 7 Dec a shape
        // drawn along the ground, look::Wall: "the wave is still a drawn
        // shape, not the actual torn-up ground being carried outward".)
        // (Where the simulation's front is, faster close in: until 9 Dec at
        // the speed of sound, a ring hundreds of metres behind the trees it
        // blew down.)
        let ring_front = s.front.reach(age as f64).min(s.reach);
        if s.ring_mps > 0.0 && ring_front < s.reach && age > 0.0 {
            let fade_out = (1.0 - ring_front / s.reach) as f32;
            // (The front's own speed there: the dust it raises a second.)
            let front_v = ((s.front.reach(age as f64 + 0.05) - s.front.reach(age as f64)) / 0.05).max(s.ring_mps);
            // (Its dust blown out at a quarter of the speed of sound, as
            // before the front ran faster close in: at a quarter of the
            // front's speed it was thrown up off the ground and hung there.)
            let speed = (0.25 * s.ring_mps) as f32 * fade_out.sqrt();
            // (As much raised off each metre of ground as when it ran at the
            // speed of sound: the faster it passes, the more a second.)
            let rate = 1.5 * fade_out * (front_v / s.ring_mps) as f32;
            let rr = s.at.0.hypot(s.at.1).max(1.0);
            let up = ((s.at.0 / rr) as f32, (s.at.1 / rr) as f32);
            let side = (-up.1, up.0);
            let w_ring = (2.5 * hh + 0.02 * ring_front) as f32;
            let low = (3.0 * hh + 0.04 * ring_front) as f32;
            let front = ring_front as f32;
            let solid = &self.g.solid;
            let up_v = &self.g.up;
            let dn = crate::tune::screen("air_dust_down", 0.1) as f32;
            self.d
                .par_chunks_mut(nx)
                .zip(self.heat.par_chunks_mut(nx))
                .zip(self.u.par_chunks_mut(nx))
                .zip(self.v.par_chunks_mut(nx))
                .zip(self.lump.par_chunks_mut(nx))
                .enumerate()
                .for_each(|(j, ((((d, _ht), u), v), lump))| {
                    for i in 0..nx {
                        let k = i + j * nx;
                        if solid[k] {
                            continue;
                        }
                        // (Only just over the ground: a cell with ground
                        // under it within `low`.)
                        let (x, y) = (x0 + (i as f64 + 0.5) * hh - s.at.0, y0 + (j as f64 + 0.5) * hh - s.at.1);
                        let a = (x as f32) * side.0 + (y as f32) * side.1;
                        if (a.abs() - front).abs() > w_ring {
                            continue;
                        }
                        let (ux, uy) = up_v[k];
                        // (How high over the ground it is, in cells: none
                        // raised further up than `low`, and less the higher.
                        // Raised alike all the way up, a 1 Mt blast's dust
                        // was a sheet 100 m deep whose thin foot didn't
                        // show, and it hung over the falling slopes; 9 Dec.)
                        let mut over = None;
                        let steps = (low / h).ceil().max(1.0) as i32;
                        for st in 1..=steps {
                            let (fi, fj) = (i as f32 - ux * st as f32, j as f32 - uy * st as f32);
                            if fi >= 0.0 && fj >= 0.0 && (fi as usize) < nx && (fj as usize) < ny && solid[fi as usize + fj as usize * nx] {
                                over = Some(st);
                                break;
                            }
                        }
                        let Some(over) = over else { continue };
                        let foot = 1.0 - (over - 1) as f32 / steps as f32;
                        let sg = a.signum();
                        // (Along the ground where it is, not along the
                        // ground's line at the blast: blown straight along
                        // that, a 1 Mt blast's dust left the hill's falling
                        // slopes and hung hundreds of metres over them; 9 Dec.)
                        let side = (-uy, ux);
                        let clump = value(s.key ^ 0x1D59, a as f64 / (0.03 * s.reach + 8.0), 0.0) as f32;
                        let w = (1.0 - ((a.abs() - front).abs() / w_ring).min(1.0)) * (clump * 1.6 - 0.3).clamp(0.0, 1.0);
                        d[i] += rate * w * dt * foot * foot * 2.0;
                        // (A little down, not up: where the ground rises
                        // the walls turn it along it, where it falls away it
                        // follows it down; `air_dust_down`.)
                        let (tu, tv) = (side.0 * sg * speed - ux * dn * speed, side.1 * sg * speed - uy * dn * speed);
                        let f = (w * dt * 6.0).min(1.0);
                        u[i] += (tu - u[i]) * f;
                        v[i] += (tv - v[i]) * f;
                        let n = value(s.key ^ 0x1D58, (x + t * 5.0) / (0.05 * s.reach + 2.0), y / (0.05 * s.reach + 2.0)) as f32;
                        lump[i] += (n - lump[i]) * f;
                    }
                });
        }
        if age < pour && s.ring_mps <= 0.0 {
            let speed = (s.reach / s.tau) as f32 * (-age / s.tau as f32).exp();
            let rate = 6.0 * (1.0 - age / pour) / pour;
            let rr = s.at.0.hypot(s.at.1).max(1.0);
            let up = ((s.at.0 / rr) as f32, (s.at.1 / rr) as f32);
            let side = (-up.1, up.0);
            let (half, deep) = (s.half as f32, (0.25 * s.half + 2.0 * hh) as f32);
            let ring = (0.6 * s.half + 2.0 * hh) as f32;
            // (How high over the rim it comes out, in crater half widths, and
            // how much of its speed is upward: tunable, data/tune.toml.)
            let top = crate::tune::screen("surge_top", 0.9) as f32;
            let rise = crate::tune::screen("surge_rise", 0.25) as f32;
            // (The same dust whatever the band's height: thicker where it's
            // lower.)
            let band = |top: f32| 0.25 * s.half as f32 + 2.0 * h + top * s.half as f32;
            let rate = rate * band(0.9) / band(top);
            let solid = &self.g.solid;
            self.d
                .par_chunks_mut(nx)
                .zip(self.heat.par_chunks_mut(nx))
                .zip(self.u.par_chunks_mut(nx))
                .zip(self.v.par_chunks_mut(nx))
                .zip(self.lump.par_chunks_mut(nx))
                .enumerate()
                .for_each(|(j, ((((d, ht), u), v), lump))| {
                    for i in 0..nx {
                        if solid[i + j * nx] {
                            continue;
                        }
                        let (x, y) = (x0 + (i as f64 + 0.5) * hh - s.at.0, y0 + (j as f64 + 0.5) * hh - s.at.1);
                        let (a, z) = ((x as f32) * side.0 + (y as f32) * side.1, (x as f32) * up.0 + (y as f32) * up.1);
                        // (From its rim, either side, low over the ground,
                        // and up out of its bowl.)
                        if (a.abs() - half).abs() > ring || z < -deep || z > top * half + 2.0 * h {
                            continue;
                        }
                        let sg = a.signum();
                        let w = 1.0 - ((a.abs() - half).abs() / ring).min(1.0);
                        d[i] += rate * w * dt;
                        if s.nuclear {
                            ht[i] += 0.25 * rate * w * dt;
                        }
                        let (tu, tv) = (side.0 * sg * speed + up.0 * rise * speed, side.1 * sg * speed + up.1 * rise * speed);
                        let f = (w * dt * 8.0).min(1.0);
                        u[i] += (tu - u[i]) * f;
                        v[i] += (tv - v[i]) * f;
                        // (Its lumpiness picked up where it comes out.)
                        let n = value(s.key ^ 0x1D57, (x + t * 3.0) / (0.12 * s.half + 2.0), y / (0.12 * s.half + 2.0)) as f32;
                        lump[i] += (n - lump[i]) * f;
                    }
                });
        }
        // Its weight (any dust in it makes it heavier than the air) and its
        // heat; its wind dying, its rising and falling more quickly than
        // its running along (it lies on the air under it); its heat going;
        // its dust settling out over its life.
        let weight = crate::tune::screen("surge_weight", WEIGHT as f64) as f32;
        let keep = (-DRAG * dt).exp();
        let keep_up = (-DRAG_UP * dt).exp();
        let cool = (-dt / COOL_S).exp();
        let settle = if age > pour { (-dt / (0.35 * s.life as f32).max(1.0)).exp() } else { 1.0 };
        {
            let (solid, upv) = (&self.g.solid, &self.g.up);
            self.u
                .par_iter_mut()
                .zip(self.v.par_iter_mut())
                .zip(self.d.par_iter_mut())
                .zip(self.heat.par_iter_mut())
                .enumerate()
                .with_min_len(4096)
                .for_each(|(k, (((u, v), d), ht))| {
                    if solid[k] {
                        return;
                    }
                    let (ux, uy) = upv[k];
                    let a = LIFT * ht.min(2.0) - weight * *d / (*d + 0.15);
                    let (uu, vv) = (*u + a * ux * dt, *v + a * uy * dt);
                    let w = uu * ux + vv * uy;
                    *u = (uu - w * ux) * keep + w * keep_up * ux;
                    *v = (vv - w * uy) * keep + w * keep_up * uy;
                    *ht *= cool;
                    *d *= settle;
                });
        }
        // Carried along by its own wind (none into the ground: let into it,
        // the dust next to the ground went into it and was lost, and the
        // surge floated over the ground on nothing).
        self.g.stop_at_walls(&mut self.u, &mut self.v);
        let mut all = self.g.advect_all(&[(&self.u, false, false), (&self.v, false, false), (&self.d, true, false), (&self.heat, true, false), (&self.lump, true, true)], &self.u, &self.v, dt);
        let mut nl = all.pop().unwrap();
        let nh = all.pop().unwrap();
        let nd = all.pop().unwrap();
        let mut nv = all.pop().unwrap();
        let mut nu = all.pop().unwrap();
        self.g.keep_where_thin(&mut nl, &self.lump, &nd);
        // Stirred: its dust and heat spreading a little into the air round
        // it (a surge thickens as it rolls, its top billowing).
        let dm = ((0.004 * s.reach * s.reach / s.tau) as f32 * dt / (h * h)).min(0.2);
        let nd = self.g.spread(&nd, dm);
        let nh = self.g.spread(&nh, dm);
        let solid = &self.g.solid;
        // Thick dust pushing out towards thin (a heavy current spreading
        // under its own weight, as water does), along the ground only
        // (pushing up as well, it swelled into round blobs); the ground
        // turning it: no wind into the ground beside it, so it runs along
        // it.
        let spread = (0.15 * (s.reach / s.tau).powi(2)) as f32;
        {
            let upv = &self.g.up;
            let d = &nd;
            let g = |k: usize, kk: Option<usize>| -> f32 {
                match kk {
                    Some(kk) if !solid[kk] => d[kk],
                    _ => d[k],
                }
            };
            nu.par_chunks_mut(nx).zip(nv.par_chunks_mut(nx)).enumerate().for_each(|(j, (ru, rv))| {
                for i in 0..nx {
                    let k = i + j * nx;
                    if solid[k] {
                        continue;
                    }
                    let l = if i > 0 { Some(k - 1) } else { None };
                    let r = if i + 1 < nx { Some(k + 1) } else { None };
                    let dn = if j > 0 { Some(k - nx) } else { None };
                    let upk = if j + 1 < ny { Some(k + nx) } else { None };
                    let (gx, gy) = ((g(k, r) - g(k, l)) * 0.5 / h, (g(k, upk) - g(k, dn)) * 0.5 / h);
                    let (ux, uy) = upv[k];
                    let gu = gx * ux + gy * uy;
                    ru[i] -= spread * (gx - gu * ux) * dt;
                    rv[i] -= spread * (gy - gu * uy) * dt;
                    if r.is_some_and(|q| solid[q]) && ru[i] > 0.0 || l.is_some_and(|q| solid[q]) && ru[i] < 0.0 {
                        ru[i] = 0.0;
                    }
                    if upk.is_some_and(|q| solid[q]) && rv[i] > 0.0 || dn.is_some_and(|q| solid[q]) && rv[i] < 0.0 {
                        rv[i] = 0.0;
                    }
                }
            });
        }
        self.u = nu;
        self.v = nv;
        self.d = nd;
        self.heat = nh;
        self.lump = nl;
    }
}

/// Steps a crater's base surge to the game's clock `now` and paints it:
/// its walls from `open`, faded by `fade` (0 to 1), in palette `pal`.
/// `ground_open`: whether a cell is clear of the ground (its walls);
/// `open`: clear of anything drawn in front of it too (rock in the air),
/// where it is painted. (Until 8 Dec its walls were `open`: every rock
/// flying through it walled off 2 m round itself and wiped the dust there,
/// ten times a second, so a blast's own debris ate its surge and held it
/// up off the ground in two floating puffs.)
/// `ball`: a glowing fireball's middle and radius (m), where it is not
/// drawn (its dust there hidden in the white-hot gas).
pub fn surge(v: &View, s: Surge, now: f64, fade: f32, pal: &Palette, open: &(dyn Fn(i64, i64) -> bool + Sync), ground_open: &(dyn Fn(i64, i64) -> bool + Sync), ball: Option<(f64, f64, f64)>) {
    let mut fields = FIELDS.lock().unwrap_or_else(|e| e.into_inner());
    // (Forgotten once it is done, or long unseen.)
    fields.retain(|_, f| now - f.s.t0 < f.s.life + 1.0 && now >= f.s.t0 - 1.0);
    DONE.lock().unwrap_or_else(|e| e.into_inner()).retain(|k, _| fields.contains_key(k));
    DONE_PIC.lock().unwrap_or_else(|e| e.into_inner()).retain(|k, _| fields.contains_key(k));
    let f = fields.entry(s.key).or_insert_with(|| Field::new(s));
    // (A picture painted off the frame, taken.)
    if let Some((k, runs)) = DONE.lock().unwrap_or_else(|e| e.into_inner()).remove(&s.key) {
        f.runs = runs;
        f.runs_ver += 1;
        f.runs_key = k;
        f.painting = false;
    }
    if let Some((k, pic)) = DONE_PIC.lock().unwrap_or_else(|e| e.into_inner()).remove(&s.key) {
        f.pic = Some(pic);
        f.pic_key = k;
        f.painting = false;
    }
    let fluid = crate::tune::screen("fluid_smoke", 0.0) > 0.5;
    // Up to the game's clock, in steps of at most STEP_S (at most half a
    // second's worth a frame: further behind, it skips ahead). Under the
    // fluid smoke, as a plume: up to a second behind, caught up in its own
    // steps; past that, started again from now (accuracy critic, 11 Dec).
    let most = if fluid { 1.0 } else { 0.5 };
    if now - f.t > most {
        f.t = now - most;
        if fluid {
            crate::fluid::note_reset(1);
        }
    }
    if fluid {
        crate::fluid::note_lag(1, now - f.t);
    }
    let t_step = std::time::Instant::now();
    // (With the fluid smoke on, in whole steps, 30 a second, its picture
    // painted once a step off the frame: see `runs`.)
    let mut steps = 0usize;
    while if fluid { now - f.t >= FLUID_STEP_S && steps < FLUID_STEPS_MOST } else { now - f.t > 1e-6 } {
        steps += 1;
        // (Under the fluid smoke a third of its rows a step, all of them
        // every tenth of a second as before: all at once, a 4 ms frame in a
        // 10 Mt blast seen close in; performance sub-milestone, 10 Dec.)
        if fluid && f.walls_t.is_finite() && f.walls_t <= now && now - f.walls_t < 0.3 {
            let per = f.g.ny.div_ceil(3);
            let j0 = f.walls_row;
            f.walls_rows(ground_open, j0, j0 + per);
            f.walls_row = if j0 + per >= f.g.ny { 0 } else { j0 + per };
            f.walls_t = now;
        } else if now - f.walls_t > 0.1 || f.walls_t > now {
            let tw = std::time::Instant::now();
            f.walls_row = 0;
            f.walls(ground_open);
            if env_on("DFT_FLOWT") {
                eprintln!("FLOWT walls {:.2} ms cells {}x{} h {}", tw.elapsed().as_secs_f64() * 1e3, f.g.nx, f.g.ny, f.g.h);
            }
            f.walls_t = now;
        }
        let dt = if fluid { FLUID_STEP_S } else { (now - f.t).min(STEP_S) };
        f.step(dt as f32);
        f.t += dt;
    }
    if env_on("DFT_FLOWDBG") && ((f.t - f.s.t0) * 2.0).fract() < 0.03 {
        let rr = f.s.at.0.hypot(f.s.at.1).max(1.0);
        let up = (f.s.at.0 / rr, f.s.at.1 / rr);
        let side = (-up.1, up.0);
        let (mut mass, mut dmax, mut lo, mut hi, mut top, mut vmax) = (0.0f64, 0.0f32, 0.0f64, 0.0f64, 0.0f64, 0.0f32);
        for j in 0..f.g.ny {
            for i in 0..f.g.nx {
                let k = i + j * f.g.nx;
                mass += f.d[k] as f64 * f.g.h * f.g.h;
                dmax = dmax.max(f.d[k]);
                vmax = vmax.max(f.u[k].hypot(f.v[k]));
                if f.d[k] > 0.05 {
                    let (x, y) = (f.g.x0 + (i as f64 + 0.5) * f.g.h - f.s.at.0, f.g.y0 + (j as f64 + 0.5) * f.g.h - f.s.at.1);
                    let a = x * side.0 + y * side.1;
                    let z = x * up.0 + y * up.1;
                    lo = lo.min(a);
                    hi = hi.max(a);
                    top = top.max(z);
                }
            }
        }
        if let Some(col) = std::env::var("DFT_FLOWCOL").ok().and_then(|c| c.parse::<f64>().ok()) {
            // (The dust up a column `col` m along from its middle: S solid,
            // digits its density in tenths.)
            let mut line = String::new();
            for zs in 0..60 {
                let z = -40.0 + zs as f64 * 3.0;
                let (x, y) = (f.s.at.0 + side.0 * col + up.0 * z, f.s.at.1 + side.1 * col + up.1 * z);
                let (gi, gj) = (((x - f.g.x0) / f.g.h).floor(), ((y - f.g.y0) / f.g.h).floor());
                if gi < 0.0 || gj < 0.0 || gi as usize >= f.g.nx || gj as usize >= f.g.ny {
                    line.push('-');
                    continue;
                }
                let k = gi as usize + gj as usize * f.g.nx;
                line.push(if f.g.solid[k] { 'S' } else { char::from_digit(((f.d[k] * 30.0) as u32).min(9), 10).unwrap() });
            }
            eprintln!("FLOWCOL reach {:.0} age {:.1} z -40.. by 3: {line}", f.s.reach, f.t - f.s.t0);
        }
        eprintln!("FLOW age {:.1} h {} n {}x{} mass {:.0} dmax {:.2} vmax {:.0} along {:.0}..{:.0} top {:.0} reach {:.0} half {:.0} tau {:.1}", f.t - f.s.t0, f.g.h, f.g.nx, f.g.ny, mass, dmax, vmax, lo, hi, top, f.s.reach, f.s.half, f.s.tau);
    }
    let step_ms = t_step.elapsed().as_secs_f64() * 1e3;
    if fade <= 0.004 {
        return;
    }
    let t_draw = std::time::Instant::now();
    draw(v, f, fade, pal, open, ball, fluid, now);
    if env_on("DFT_FLOWT") {
        eprintln!("FLOWT step {:.2} draw {:.2} cells {}x{}", step_ms, t_draw.elapsed().as_secs_f64() * 1e3, f.g.nx, f.g.ny);
    }
}

/// Paints it in blocks of the world's grain (by the zoom alone: the same
/// all its life), its dust between the cells' values, its lumpiness and
/// a block's own roll in it; lit from above, darker at its foot.
#[allow(clippy::too_many_arguments)]
fn draw(v: &View, f: &mut Field, fade: f32, pal: &Palette, open: &(dyn Fn(i64, i64) -> bool + Sync), ball: Option<(f64, f64, f64)>, cached: bool, now: f64) {
    let (l, b, r, t) = v.bounds();
    let grid = grid_m(v);
    let m = ((0.5 * (r - l) * (t - b) / 150_000.0).sqrt() / grid).ceil().max(1.0) * grid;
    let (fx1, fy1) = (f.g.x0 + f.g.nx as f64 * f.g.h, f.g.y0 + f.g.ny as f64 * f.g.h);
    // (The view and a block round it: a margin of 64-block steps, as
    // plume.rs's, painted two and a half times the blocks each step, and a
    // field this big steps nearly every frame anyway.)
    let (vl, vb, vr, vt) = (l - m, b - m, r + m, t + m);
    let (x0, x1) = (f.g.x0.max(vl), fx1.min(vr));
    let (y0, y1) = (f.g.y0.max(vb), fy1.min(vt));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    // (Its picture between steps the last one's, put before anything is
    // worked out for a new one: each cell's light was worked out every
    // frame and thrown away on half of them; performance sub-milestone,
    // 10 Dec.)
    let (i0, i1) = ((x0 / m).floor() as i64, (x1 / m).ceil() as i64);
    let (j0, j1) = ((y0 / m).floor() as i64, (y1 / m).ceil() as i64);
    // (The fireball beside it, rounded to 8 blocks: it thins into its edge.)
    let bq = ball.map_or(0, |b| ((b.2 / (8.0 * m)).round() as i64) << 20 ^ ((b.0 / (8.0 * m)).round() as i64) ^ ((b.1 / (8.0 * m)).round() as i64) << 40);
    let key = (f.t, m, i0, i1, j0, j1, (fade * 64.0).round() as i64, bq);
    // (On the graphics card: painted once a step into a picture, as the
    // runs are, and drawn every frame moved along its wind: fluidpic.rs.)
    if cached && crate::tune::screen("fluid_gpu", 1.0) > 0.5 {
        if key != f.pic_key || f.pic.is_none() {
            let job_open = JOB_OPEN.lock().unwrap_or_else(|e| e.into_inner()).clone();
            match job_open {
                Some(jo) if f.pic.is_some() => {
                    if !f.painting {
                        f.painting = true;
                        let mut snap = f.snap();
                        let wind = f.wind();
                        snap.u = Vec::new();
                        let pal0: &'static [[f32; 3]] = pal.0;
                        let (id, t) = (f.s.key, f.t);
                        crate::sim::job_pool().spawn(move || {
                            let pic = with_cell(&snap, m, fade, &Palette(pal0), &*jo, ball, |cell| crate::fluidpic::paint(i0, i1, j0, j1 - 1, m, t, Some(wind), cell));
                            DONE_PIC.lock().unwrap_or_else(|e| e.into_inner()).insert(id, (key, std::sync::Arc::new(pic)));
                        });
                    }
                }
                _ => {
                    let wind = f.wind();
                    let pic = with_cell(f, m, fade, pal, open, ball, |cell| crate::fluidpic::paint(i0, i1, j0, j1 - 1, m, f.t, Some(wind), cell));
                    f.pic = Some(std::sync::Arc::new(pic));
                    f.pic_key = key;
                }
            }
        }
        if let Some(pic) = &f.pic {
            crate::fluidpic::show(f.s.key, pic, now);
        }
        return;
    }
    if cached && key == f.runs_key {
        crate::look::put_runs_cached(v, m, &f.runs, f.runs_ver, (0, 0), &mut f.recs);
        return;
    }
    if !cached {
        with_cell(f, m, fade, pal, open, ball, |cell| crate::look::paint_rows(v, m, j0, j1, |_| [(i0, i1), (0, -1)], cell));
        return;
    }
    if env_on("DFT_FLOWKEY") {
        eprintln!("FLOWKEY old {:?} new {:?}", f.runs_key, key);
    }
    // (Painted off the frame on the background pool from a copy of the
    // fluid, its last picture put meanwhile: painted on the frame, 30 times
    // a second, a 10 Mt air blast's dust seen close in was 4 ms each time;
    // performance sub-milestone, 10 Dec. Its first picture on the frame.)
    let job_open = JOB_OPEN.lock().unwrap_or_else(|e| e.into_inner()).clone();
    match job_open {
        Some(jo) if !f.runs.is_empty() => {
            if !f.painting {
                f.painting = true;
                let snap = f.snap();
                let pal0: &'static [[f32; 3]] = pal.0;
                let id = f.s.key;
                crate::sim::job_pool().spawn(move || {
                    let runs = with_cell(&snap, m, fade, &Palette(pal0), &*jo, ball, |cell| crate::look::paint_runs(j0, j1, |_| [(i0, i1), (0, -1)], cell));
                    DONE.lock().unwrap_or_else(|e| e.into_inner()).insert(id, (key, runs));
                });
            }
        }
        _ => {
            let runs = with_cell(f, m, fade, pal, open, ball, |cell| crate::look::paint_runs(j0, j1, |_| [(i0, i1), (0, -1)], cell));
            f.runs = runs;
            f.runs_ver += 1;
            f.runs_key = key;
        }
    }
    crate::look::put_runs_cached(v, m, &f.runs, f.runs_ver, (0, 0), &mut f.recs);
}

/// Its look block by block (the dust between its cells' values, its
/// lumpiness, a block's own roll, its light), handed to `then`.
fn with_cell<R>(f: &Field, m: f64, fade: f32, pal: &Palette, open: &(dyn Fn(i64, i64) -> bool + Sync), ball: Option<(f64, f64, f64)>, then: impl FnOnce(&(dyn Fn(i64, i64) -> Option<[f32; 4]> + Sync)) -> R) -> R {
    let seed = f.s.key;
    // (With the fluid smoke on, no billowing by a noise drifting with the
    // clock: its lumps slid over the flowing dust as if drawn on it, the
    // knots' fault (Benjamin, 10 Dec: "looks like there's sprites drawn
    // over the fluid sim"). Its texture only the lumpiness its own flow
    // carries, a little stronger.)
    let fluid = crate::tune::screen("fluid_smoke", 0.0) > 0.5;
    let lumpy = crate::tune::screen("surge_lump", 0.9) as f32 * if fluid { 1.4 } else { 1.0 };
    let billow = if fluid { 0.0 } else { crate::tune::screen("surge_billow", 0.1) * f.s.reach };
    // Each cell's light, once (thin dust over it, its top; thick under it,
    // its foot in its own shadow), and its heat.
    let shade: Vec<f32> = {
        use rayon::prelude::*;
        crate::sim::on_draw_pool(|| {
            (0..f.g.nx * f.g.ny)
                .into_par_iter()
                .map(|k| {
                    let d = f.d[k];
                    if d < 0.015 {
                        return 0.0;
                    }
                    let (i, j) = ((k % f.g.nx) as f32 + 0.5, (k / f.g.nx) as f32 + 0.5);
                    let (ux, uy) = f.g.up[k];
                    let above = f.sample(&f.d, i + ux * 1.5, j + uy * 1.5);
                    let below = f.sample_own(&f.d, i - ux * 1.5, j - uy * 1.5, d);
                    (if above < 0.35 * d { -0.18 } else if below < 0.35 * d { 0.12 } else { 0.0 }) + if above > d * 1.2 { 0.1 } else { 0.0 }
                })
                .collect()
        })
    };
    let near_wall = |k: usize| {
        let (i, j) = (k % f.g.nx, k / f.g.nx);
        f.g.solid[k] || (i > 0 && f.g.solid[k - 1]) || (i + 1 < f.g.nx && f.g.solid[k + 1]) || (j > 0 && f.g.solid[k - f.g.nx]) || (j + 1 < f.g.ny && f.g.solid[k + f.g.nx])
    };
    let cell = |i: i64, j: i64| -> Option<[f32; 4]> {
        let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
        // (Billowing: where each block looks into the dust pushed about by
        // a coarse noise drifting with the clock, two octaves, so its edge
        // churns in lumps instead of a smooth outline. Tunable,
        // `surge_billow`: how far at most, a share of its reach; its
        // noise scaled to its reach too, so a big one billows as much.)
        // (The block's own place first: never painted into the ground. Tested where the
        // billowing had moved it to, a 1 Mt surge's dust was painted over
        // the hillside 100 m into the ground: 8 Dec.)
        let (x_own, y_own) = (x, y);
        let (ox, oy) = (((x - f.g.x0) / f.g.h) as f32, ((y - f.g.y0) / f.g.h) as f32);
        if ox < 0.0 || oy < 0.0 {
            return None;
        }
        let own = (ox as usize).min(f.g.nx - 1) + (oy as usize).min(f.g.ny - 1) * f.g.nx;
        // (By the world's own cell where it is drawn, by the ground: a
        // block in the open in a cell mostly ground takes its open
        // neighbours' dust, below.)
        if (f.g.solid[own] || near_wall(own)) && !open(x_own.floor() as i64, y_own.floor() as i64) {
            // (Marked as ground for its picture on the graphics card: no
            // dust moved onto it. Painted into runs, dropped.)
            return Some(crate::fluidpic::GROUND);
        }
        // (The dust beside a cell mostly ground, for the blocks in the
        // open in it: the most of its open neighbours'.)
        let beside = |k: usize, of: &[f32]| -> f32 {
            let (i, j) = (k % f.g.nx, k / f.g.nx);
            let mut best = 0.0f32;
            for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)] {
                let (ni, nj) = (i as i64 + di, j as i64 + dj);
                if ni >= 0 && nj >= 0 && (ni as usize) < f.g.nx && (nj as usize) < f.g.ny {
                    let q = ni as usize + nj as usize * f.g.nx;
                    if !f.g.solid[q] {
                        best = best.max(of[q]);
                    }
                }
            }
            best
        };
        // (Thinning into a glowing fireball's edge, none inside it.)
        let in_ball = ball.map_or(1.0, |(cx, cy, r)| (((x_own - cx).hypot(y_own - cy) / r - 0.8) / 0.25).clamp(0.0, 1.0) as f32);
        if in_ball <= 0.0 {
            return None;
        }
        let (x, y) = if billow > 0.0 {
            let tt = f.t - f.s.t0;
            let sc = f.s.reach / 100.0;
            let w = |k: u64, sz: f64| (value(seed ^ k, x / (sz * sc) + 0.31 * tt / sc.sqrt(), y / (sz * sc) - 0.23 * tt / sc.sqrt()) - 0.5) * 2.0;
            (x + billow * (0.65 * w(0xB1, 14.0) + 0.35 * w(0xB3, 5.0)), y + billow * (0.65 * w(0xB2, 14.0) + 0.35 * w(0xB4, 5.0)))
        } else {
            (x, y)
        };
        let (gx, gy) = (((x - f.g.x0) / f.g.h) as f32, ((y - f.g.y0) / f.g.h) as f32);
        // (Billowed into the ground or off the grid: its own place instead,
        // so its foot stays on the ground. Unbillowed in every cell beside
        // the ground, a 1 Mt surge's foot drew as pale squares: 8 Dec.)
        let (gx, gy) = if gx < 0.0 || gy < 0.0 || gx as usize >= f.g.nx || gy as usize >= f.g.ny || f.g.solid[gx as usize + gy as usize * f.g.nx] { (ox, oy) } else { (gx, gy) };
        let ci = (gx as usize).min(f.g.nx - 1) + (gy as usize).min(f.g.ny - 1) * f.g.nx;
        // (Beside the ground, the ground counts as what is here: averaged
        // with it as nothing, the dust's foot thinned to nothing and it
        // floated over the ground.)
        let d = if f.g.solid[ci] { beside(ci, &f.d) } else { f.sample_own(&f.d, gx, gy, f.d[ci]) };
        // (An air blast's wind dust, thin, not at all: its lumps lifted
        // scattered specks of it all over the sky, confetti up to the
        // fireball; 8 Dec.)
        if d < if f.s.ring_mps > 0.0 { 0.08 } else { 0.015 } {
            return None;
        }
        let lump = if f.g.solid[ci] { beside(ci, &f.lump) } else { f.sample_own(&f.lump, gx, gy, f.lump[ci]) };
        let g = patch(seed, i, j);
        // (Thinning to nothing well inside its grid's edge: never cut off
        // in a straight line there.)
        let edge = (gx.min(gy).min(f.g.nx as f32 - gx).min(f.g.ny as f32 - gy) / 12.0).clamp(0.0, 1.0);
        // (How much its lumpiness breaks it up, edge most of all:
        // tunable, `surge_lump`; at 0.9 its edge read as a smooth outline.)
        let dv = (d * (1.0 + lumpy * (lump - 0.5)) + 0.12 * g as f32) * edge;
        if dv < 0.05 {
            return None;
        }
        // Lit from above: its light, and its heat, between the cells' as
        // its dust is. (Each cell's own, a 10 Mt air blast's dust, in cells
        // 341 m across, stood in straight-edged boxes a light step apart:
        // the build critics, 11 Dec. The billowing that hid the cells'
        // edges is off under the fluid smoke.)
        let step = if f.g.solid[ci] { shade[ci] } else { f.sample_own(&shade, gx, gy, shade[ci]) } as f64;
        let heat = if f.g.solid[ci] { f.heat[ci] } else { f.sample_own(&f.heat, gx, gy, f.heat[ci]) };
        let c = if heat > 0.35 {
            crate::look::FIRE.at((0.75 - 0.25 * (heat as f64 - 0.35) + 0.2 * (lump as f64 - 0.5)).clamp(0.45, 0.95))
        } else if fluid {
            // (As the fluid smoke's gas is drawn (plume.rs): its tone, its
            // light, its texture, one body with the cloud over it.)
            pal.at(0.45 + 0.5 * (lump as f64 - 0.5) + step + 0.08 * g)
        } else {
            pal.at(0.25 + 0.45 * (dv as f64 - 0.5).clamp(-0.5, 0.5) + 0.35 * (lump as f64 - 0.5) + step + 0.12 * g)
        };
        // (With the fluid smoke on, as its gas is drawn: a hard edge and its
        // opacity in quarter steps by its thickness, not a soft dithered
        // ramp, which read as fluffy puffs beside it.)
        if fluid && dv < 0.14 {
            return None;
        }
        let a0 = if fluid {
            if dv < 0.25 { 0.5 } else if dv < 0.45 { 0.75 } else { 1.0 }
        } else {
            ((dv - 0.05) / 0.35).clamp(0.0, 0.88)
        };
        // (Thin dust not at all: drawn, the whole of its grid stood in a
        // faint box.)
        let a = alpha_dither(a0 * fade * in_ball, patch(seed ^ 0xA1FA, i, j));
        Some([c[0], c[1], c[2], a])
    };
    then(&cell)
}

/// Whether a debug switch is set, read once (asked every frame).
fn env_on(name: &'static str) -> bool {
    static SEEN: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    SEEN.get_or_init(|| ["DFT_FLOWT", "DFT_FLOWKEY", "DFT_FLOWDBG"].iter().filter(|n| std::env::var_os(n).is_some()).map(|n| n.to_string()).collect()).iter().any(|n| n == name)
}
