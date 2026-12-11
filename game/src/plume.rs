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
/// A fluid's walls are found a slice of rows a step: all of them every this
/// many steps (half a second at STEP_S).
const WALL_SLICES: usize = 10;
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
/// The air it is in: one wind for the whole body, blowing the same way
/// round it, still at the ground and growing with height (a 1/7 power
/// profile), this fast at 1 km (m/s; today's, on the lever's `smoke_wind`:
/// 7 m/s at its real end, a typical day's); and how hard the air itself is
/// churning (its turbulence's dissipation, m^2/s^3: eddies some 1.2 m/s
/// across 400 m, Stull 1988), each eddy as fast as (eps L)^1/3, its
/// smallest the strongest at tearing (the accuracy critic, break-up round).
const WIND_1KM: f64 = 10.0;
/// A rising thermal's own churn, as a share of its rise speed (its biggest
/// eddies, half its size; smaller ones slower by (L/a)^1/3): a thermal's
/// inner motion runs at about its rise speed (the accuracy critic,
/// break-up round), and it is what billows its cap, in the fluid itself
/// (Benjamin, 10 Dec: no knots drawn over it).
/// (0.6 until Benjamin, 10 Dec: "the smoke movement is way too fast within
/// the cloud".)
const CHURN: f64 = 0.15;
/// How fast a thermal's gas rolls round its ring inside it, as a share of
/// Hill's vortex's (Benjamin, 10 Dec, as above: a game rule; at 1, its
/// texture spun round in seconds).
const ROLL: f64 = 0.4;
const AIR_EPS: f64 = 0.0043;
/// Breaking up: its tears, from its carried texture, take the whole of it
/// by the end (past the texture's highest, its thick parts' lean included).
const TEAR_END: f32 = 1.25;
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
    /// What its smoke is (0 the plume's own palette, an explosive's soot; 1
    /// rock dust), carried with it and drawn by it (art critic's challenge,
    /// 10 Dec: one plume with two tracers, not two plumes).
    pub tint: f32,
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
    /// Its smoke's tint (see `Source::tint`).
    tint: f32,
    /// How much of it has been handed to the gas already (a blast's cloud
    /// hands its knots over across two seconds, not at once).
    handed: f32,
}

struct Plume {
    /// Its grid (fluid.rs): where, how fine, its walls.
    g: crate::fluid::Grid,
    /// Its smoke's colours once cooled, and how long its knots are drawn
    /// as bodies of their own (s) (`style`; DUST and KNOT_OWN_S by default).
    pal: &'static crate::look::Palette,
    knot_own: f64,
    /// How quickly its wind dies (a share a second; DRAG by default), and
    /// how much its knots stretch along their way (1 by default): a blast's
    /// cloud is a bubble rising, its wake soon still, not a jet.
    drag: f32,
    stretch: f64,
    /// How much a knot grows with the way it has come (a share of it: 0.12,
    /// a jet drawing in air; a blast's knots ride their cloud).
    grow: f64,
    /// How quickly its smoke thins out (s; THIN_S by default): a blast's
    /// cloud fed as it rises, what it leaves behind soon gone.
    thin_s: f32,
    /// How quickly a knot's fire cools (s; 1.6 by default).
    knot_cool: f32,
    /// Where on its palette its cooled smoke sits (0 its lightest, 1 its
    /// darkest; 0.52 by default).
    tone: f64,
    /// Jacobi passes of the pressure solve each step (0 none: the ion's).
    project: usize,
    /// Shaded by its palette's steps, and broken into holes as it fades (a
    /// blast's cloud), not by a multiplier (the ion's).
    shade_steps: bool,
    /// How quickly its rock dust mixes into its soot (s; 0 never).
    tint_fade: f32,
    /// Its knots' area budget (m², 0 none).
    knot_area: f64,
    /// Its cells from the top down along its up (the sky light's order,
    /// worked out once).
    sky_order: Vec<u32>,
    /// Its sky light (`sky_light`) as worked out after its last step, and
    /// the time it was worked out at.
    sky: Vec<f32>,
    sky_t: f64,
    /// A knot's body as a share of the source it came from (0.22), and how
    /// much of its smoke is laid down as gas round it, a veil (0.12).
    knot_r: f64,
    veil: f32,
    /// How much of it is drawn (0 to 1): a blast's cloud fading out as it
    /// leaves (`fade`).
    fade: f32,
    /// Its frame's motion (m/s, world): everything in it carried along
    /// besides its own wind (`carry`); and how far it has been carried in
    /// all (m), so each block's grain rides with it.
    carry: (f32, f32),
    carried: (f64, f64),
    /// A rising thermal's own flow added to its wind (`hill`), in place of
    /// carrying it all (the accuracy critic's challenge, 10 Dec).
    hill: Option<Hill>,
    /// Where its smoke fades into space (from the body's middle, m: gone
    /// from the first to nothing at the second; `space`): by each block's
    /// own height, so dust near the ground doesn't fade because its cap
    /// is high (accuracy critic, 10 Dec).
    space: Option<(f64, f64)>,
    /// Its break-up into the air (`disperse`): from when (game s), over how
    /// long (s), and the size of the air's eddies that tear it apart (m).
    disperse: Option<(f64, f64, f64)>,
    /// Its mouth's height (from the body's middle, m).
    base: f64,
    up: (f32, f32),
    u: Vec<f32>,
    v: Vec<f32>,
    d: Vec<f32>,
    heat: Vec<f32>,
    /// How freshly hot (glowing): cools in a second or two, while `heat`
    /// (which lifts it) lasts.
    glow: Vec<f32>,
    lump: Vec<f32>,
    /// Breaking up (`disperse`): where each cell's gas was in its carried
    /// frame when the break-up began (m), carried with the gas since, so its
    /// grain and its tears ride with the air's eddies rather than sliding
    /// under them (art critic, break-up round).
    grain: Option<(Vec<f32>, Vec<f32>)>,
    /// Breaking up: the widest it has been across (`width`), how much it
    /// has spread out of the slice as well.
    widest: f64,
    /// Breaking up: its tear texture cell by cell, from its carried
    /// coordinates, with each cell's lowest of its neighbours' (so a rag
    /// thinner than a couple of cells is torn through): drawn by sampling.
    tear: Vec<f32>,
    /// A blast's cloud: how big its billows are (m; its thermal's size, the
    /// last it was told), 0 none.
    billow: f64,
    /// How far the body's wind has carried its thermal's middle (`hill`)
    /// sideways (m, world): the thermal drifts with the wind as one body.
    drift: (f64, f64),
    /// What its smoke is, cell by cell (see `Source::tint`).
    tint: Vec<f32>,
    /// A channel the beam bores through its own smoke (where it enters,
    /// its way, its width, how hard): the air it heats shoves the smoke
    /// aside (cinematic critic's challenge, round eleven).
    channel: Option<((f64, f64), (f64, f64), f64, f64)>,
    walls_t: f64,
    /// The next row its walls are found from (`WALL_SLICES`).
    walls_row: usize,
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
    /// Its runs' version (bumped each time they are worked out again) and
    /// the screen's records last made from them (`look::put_runs_cached`).
    runs_ver: u64,
    recs: (u64, Vec<[u32; 4]>),
    /// Drawn on the graphics card (`fluid_gpu`, 11 Dec: fluidpic.rs): its
    /// last picture, painted when its runs would have been.
    pic: Option<std::sync::Arc<crate::fluidpic::Picture>>,
}

/// How long a knot is drawn as its own body (s).
const KNOT_OWN_S: f64 = 6.0;
/// How thick knot `k` is drawn at `age` (0 to 1): in at once, then out over
/// its last half life; or (`keep`, a blast's cloud) never out, its smoke all
/// handed to the gas at the end: thinned on its own first, a kiloton cap's
/// knots handed on almost nothing at 20 s, and the cloud was gone at once
/// (Benjamin, 10 Dec: it "just disappears").
fn knot_a(k: &Knot, age: f64, keep: bool) -> f32 {
    let out = if keep { 0.0 } else { 0.5 * k.life };
    let life = if keep { f64::INFINITY } else { k.life };
    (k.dust / 24.0).min(1.0) * crate::look::envelope(age, life, 0.15, out) as f32
}

/// The most knots drawn as bodies of their own, all plumes together.
const KNOTS_MOST: usize = 700;

/// The view the plumes were last drawn in (left, bottom, right, top).
static VIEW: Mutex<Option<(f64, f64, f64, f64)>> = Mutex::new(None);

/// How long the light in the smoke takes to fade (s).
const LIT_FADE_S: f32 = 0.45;

/// How long a blast cloud's knot takes to hand itself to the gas (s).
const HAND_S: f64 = 2.0;

/// Knot density past which a cell takes no more knots (perf).
const KNOT_FULL: f32 = 1.5;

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

/// The drawing pass's parts' times (DFT_PLUMEPROF; ns): rock in the air,
/// the ground's runs, the drones' pass.
pub static DPROF: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];
pub fn dprof(i: usize, t: std::time::Instant) {
    DPROF[i].fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
}

/// Value noise in [0, 1) for drawing only (the knots' mottle, block by
/// block): a 32-bit hash, not the simulation's 64-bit one, which must agree
/// across machines; the same kind of noise, about twice as quick (perf,
/// 10 Dec).
#[inline]
fn vfast(seed: u64, x: f64, y: f64) -> f64 {
    #[inline]
    fn h(s: u32, i: i32, j: i32) -> f32 {
        let mut z = s ^ (i as u32).wrapping_mul(0x8DA6_B343) ^ (j as u32).wrapping_mul(0xD816_3841);
        z ^= z >> 16;
        z = z.wrapping_mul(0x7FEB_352D);
        z ^= z >> 15;
        z = z.wrapping_mul(0x846C_A68B);
        z ^= z >> 16;
        (z >> 8) as f32 * (1.0 / 16_777_216.0)
    }
    let s32 = (seed ^ (seed >> 32)) as u32;
    let (xf, yf) = (x.floor(), y.floor());
    let (xi, yi) = (xf as i32, yf as i32);
    let (tx, ty) = ((x - xf) as f32, (y - yf) as f32);
    let (tx, ty) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
    let (v00, v10, v01, v11) = (h(s32, xi, yi), h(s32, xi + 1, yi), h(s32, xi, yi + 1), h(s32, xi + 1, yi + 1));
    let a = v00 + (v10 - v00) * tx;
    let b = v01 + (v11 - v01) * tx;
    (a + (b - a) * ty) as f64
}

static PLUMES: LazyLock<Mutex<HashMap<u64, Plume>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

// Stepped off the frame (the performance critic's challenge, 10 Dec: "Take
// the fluid off the frame"): a plume due a step is taken out of `PLUMES` and
// stepped on the drawing pool while the frame goes on; meanwhile its last
// picture is drawn from its `Ghost`, and what is poured in waits in its
// `Inbox`. Stepped inline, every third frame paid a whole step: the drawing's
// worst frame was 3-4 times its mean.

/// A plume's id among the fluids drawn on the card (fluidpic.rs): apart
/// from the crater surges' keys.
const PIC_ID: u64 = 0x9E37_79B9_0000_0000;

/// A plume being stepped off the frame: its last picture, drawn meanwhile.
struct Ghost {
    pic: Option<std::sync::Arc<crate::fluidpic::Picture>>,
    runs: Vec<crate::look::BlockRun>,
    runs_ver: u64,
    recs: (u64, Vec<[u32; 4]>),
    carry: (f32, f32),
    t: f64,
    drift: (f64, f64),
    m: f64,
}

/// What reached a plume while it was out, poured in when it is back.
#[derive(Default)]
struct Inbox {
    sources: Vec<Source>,
}

static OUT: LazyLock<Mutex<HashMap<u64, Ghost>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static INBOX: LazyLock<Mutex<HashMap<u64, Inbox>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
static DONE: LazyLock<Mutex<Vec<(u64, Plume)>>> = LazyLock::new(|| Mutex::new(Vec::new()));

/// What a plume was last drawn with: its view, the beams through it and the
/// flashes in it, for its step's job to paint its next picture off the
/// frame for the same view (performance sub-milestone, 10 Dec).
#[derive(Clone)]
struct PaintCtx {
    v: View,
    grid: f64,
    shafts: Vec<Shaft>,
    flashes: Vec<Flash>,
}

static PAINT_CTX: LazyLock<Mutex<HashMap<u64, PaintCtx>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// The ground's heights round the body, as drawn this frame (the screen's
/// `under`: below them is ground): see `ground`.
static GROUND: Mutex<Option<std::sync::Arc<Vec<f32>>>> = Mutex::new(None);

/// The ground's heights round the body (one radius a step of angle, from
/// +x) as the screen has them this frame: what is under them is ground, as
/// the drawing's `under` (drones.rs) has it, for plumes painted off the
/// frame.
pub fn ground(h: Option<std::sync::Arc<Vec<f32>>>) {
    *GROUND.lock().unwrap_or_else(|e| e.into_inner()) = h;
}

/// Whether (x, y) is under `h`'s ground (as drones.rs's `under`).
fn under_heights(h: &[f32], x: f64, y: f64) -> bool {
    let n = h.len();
    if n == 0 {
        return false;
    }
    let a = y.atan2(x);
    let tt = (a.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU) * n as f64;
    let i = tt.floor() as usize % n;
    let f = tt - tt.floor();
    let g = h[i] as f64 * (1.0 - f) + h[(i + 1) % n] as f64 * f;
    x.hypot(y) < g
}

/// The plumes stepped since the last look, back in `ps` with their pictures.
fn reclaim(ps: &mut HashMap<u64, Plume>) {
    let done = std::mem::take(&mut *DONE.lock().unwrap_or_else(|e| e.into_inner()));
    if done.is_empty() {
        return;
    }
    let mut out = OUT.lock().unwrap_or_else(|e| e.into_inner());
    for (id, mut p) in done {
        if let Some(g) = out.remove(&id) {
            // (Painted in its job: its new picture kept; else its last.)
            if p.runs_ver == g.runs_ver {
                p.runs = g.runs;
            }
            p.recs = g.recs;
        }
        ps.insert(id, p);
    }
}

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
        let g = crate::fluid::Grid::new(x0, y0, x1, y1, CELLS, 2.0);
        let n = g.n();
        Plume { g, pal: &DUST, knot_own: KNOT_OWN_S, drag: DRAG, stretch: 1.0, grow: 0.12, thin_s: THIN_S, knot_cool: 1.6, tone: 0.52, project: 0, shade_steps: false, tint_fade: 0.0, knot_area: 0.0, sky_order: Vec::new(), sky: Vec::new(), sky_t: f64::NAN, knot_r: 0.22, veil: 0.12, fade: 1.0, carry: (0.0, 0.0), carried: (0.0, 0.0), hill: None, space: None, disperse: None, base: mouth.0.hypot(mouth.1), up: (up.0 as f32, up.1 as f32), u: vec![0.0; n], v: vec![0.0; n], d: vec![0.0; n], heat: vec![0.0; n], glow: vec![0.0; n], lump: vec![0.5; n], grain: None, widest: 0.0, tear: Vec::new(), billow: 0.0, drift: (0.0, 0.0), tint: vec![0.0; n], channel: None, walls_t: f64::NEG_INFINITY, walls_row: 0, t: now, fed_t: now, seed, settle: 1.0, show: vec![0.0; n], knots: Vec::new(), lit_prev: vec![0.0; n], lit_t: f64::NEG_INFINITY, runs: Vec::new(), runs_key: (f64::NAN, 0.0, 0, 0, 0, 0), runs_ver: 0, recs: (u64::MAX, Vec::new()), pic: None }
    }

    fn sample(&self, f: &[f32], fx: f32, fy: f32, own: f32) -> f32 {
        self.g.sample(f, fx, fy, own)
    }

    fn at(&self, f: &[f32], p: (f64, f64)) -> f32 {
        self.g.at(f, p)
    }

    /// Its cells' light from the sky (see `draw`), at `now` for its knots'
    /// ages: from its own density, knots and walls alone, so its step's job
    /// can work it out off the frame.
    fn sky_light(&self, now: f64) -> Vec<f32> {
        let p = self;
        let (nx, ny, h) = (p.g.nx, p.g.ny, p.g.h);
        let _ = ny;
        if p.shade_steps {
            let ext = (p.g.nx.max(p.g.ny) as f64 * h) as f32;
            let mut ld: Vec<f32> = p.d.iter().zip(p.show.iter()).map(|(a, b)| a + b).collect();
            for k in &p.knots {
                let age = now - k.born;
                let rr = k.r0 * (1.0 + age / 4.0).powf(0.45) + p.grow * k.travel;
                let a = knot_a(k, age, p.shade_steps) * (1.0 - k.handed);
                let (ci, cj) = ((k.p.0 - p.g.x0) / h, (k.p.1 - p.g.y0) / h);
                let rc = (rr / h).max(0.5);
                let (ia, ib) = ((ci - rc).floor().max(0.0) as usize, ((ci + rc).ceil() as usize).min(nx - 1));
                let (ja, jb) = ((cj - rc).floor().max(0.0) as usize, ((cj + rc).ceil() as usize).min(ny - 1));
                if ci + rc < 0.0 || cj + rc < 0.0 {
                    continue;
                }
                for j in ja..=jb {
                    for i in ia..=ib {
                        let q = 1.0 - ((i as f64 + 0.5 - ci).hypot(j as f64 + 0.5 - cj) / rc).min(1.0);
                        ld[i + j * nx] += 2.0 * a * q as f32;
                    }
                }
            }
            let kx = 10.0 / ext * h as f32;
            // (Carried down along its true up, cell by cell from the top,
            // each lit from where its light came from one cell up, between
            // the cells there that are already lit; rock stops it: marched
            // along the nearer grid axis, a blast round the planet was lit
            // from the side, and light went through the ground; art
            // critic, round five.)
            let (ux, uy) = (p.up.0 as f64, p.up.1 as f64);
            let proj = |k: usize| ((k % nx) as f64) * ux + ((k / nx) as f64) * uy;
            let order = &p.sky_order;
            // (Each cell's light is what reached it (`l`); what it passes on
            // is dimmed by its own smoke (`lo`).)
            let mut l = vec![1.0f32; nx * ny];
            let mut lo = vec![1.0f32; nx * ny];
            // (How many solid cells deep each is along the light, counted
            // down from the last open one: see `dens` below.)
            let mut deep = vec![0.0f32; nx * ny];
            for &k in order.iter() {
                let k = k as usize;
                let (i, j) = ((k % nx) as f64, (k / nx) as f64);
                let pk = proj(k);
                let (fx, fy) = (i + ux, j + uy);
                let (x0, y0) = (fx.floor(), fy.floor());
                let (tx, ty) = (fx - x0, fy - y0);
                let mut sum = 0.0f64;
                let mut wsum = 0.0f64;
                let mut outside = 0.0f64;
                let mut dsum = 0.0f64;
                for (di, dj, w) in [(0.0, 0.0, (1.0 - tx) * (1.0 - ty)), (1.0, 0.0, tx * (1.0 - ty)), (0.0, 1.0, (1.0 - tx) * ty), (1.0, 1.0, tx * ty)] {
                    if w <= 1e-6 {
                        continue;
                    }
                    let (ci, cj) = (x0 + di, y0 + dj);
                    if ci < 0.0 || cj < 0.0 || ci >= nx as f64 || cj >= ny as f64 {
                        outside += w;
                        continue;
                    }
                    let q = ci as usize + cj as usize * nx;
                    if proj(q) > pk {
                        sum += w * lo[q] as f64;
                        dsum += w * deep[q] as f64;
                        wsum += w;
                    }
                }
                let came = if wsum + outside > 1e-6 { ((sum + outside) / (wsum + outside)) as f32 } else { 1.0 };
                // (Rock stops it. A thin solid, two cells or less along the
                // light (a tree's canopy), lets a fifth or so through:
                // stopped dead, a tree over a fissure's dust cast a
                // straight-sided dark column down through it, a box; let
                // through all rock as smoke, 100 m of it passed half the
                // light (art and accuracy critics, 10 Dec).)
                let dk = if p.g.solid[k] { 1.0 + if wsum > 1e-6 { (dsum / wsum) as f32 } else { 0.0 } } else { 0.0 };
                deep[k] = dk;
                let dens = if dk > 2.5 { 1e3 } else if dk > 0.0 { 20.0 + ld[k] } else { ld[k] };
                l[k] = came;
                lo[k] = came * (-kx * dens).exp();
            }
            l
        } else {
            Vec::new()
        }
    }

    /// Its cells in order down from the sky (see `sky_order`).
    fn ensure_sky_order(&mut self) {
        let (nx, ny) = (self.g.nx, self.g.ny);
        if self.shade_steps && self.sky_order.len() != nx * ny {
            let (ux, uy) = (self.up.0 as f64, self.up.1 as f64);
            let proj = |k: usize| ((k % nx) as f64) * ux + ((k / nx) as f64) * uy;
            let mut order: Vec<u32> = (0..(nx * ny) as u32).collect();
            order.sort_unstable_by(|&a, &b| proj(b as usize).total_cmp(&proj(a as usize)));
            self.sky_order = order;
        }
    }

    /// How wide its shown smoke is across (m): its spread sideways,
    /// weighted by how much is shown (the root of its variance).
    fn width(&self) -> f64 {
        let (nx, h, x0, y0) = (self.g.nx, self.g.h, self.g.x0, self.g.y0);
        let side = (-self.up.1 as f64, self.up.0 as f64);
        let (m, sx, sxx) = self.show.par_iter().enumerate().with_min_len(4096).map(|(k, &w)| {
            if w <= 0.0 {
                return (0.0, 0.0, 0.0);
            }
            let (x, y) = (x0 + ((k % nx) as f64 + 0.5) * h, y0 + ((k / nx) as f64 + 0.5) * h);
            let s = (x - x0) * side.0 + (y - y0) * side.1;
            let w = w as f64;
            (w, w * s, w * s * s)
        }).reduce(|| (0.0, 0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
        if m <= 1e-6 {
            return 0.0;
        }
        (sxx / m - (sx / m).powi(2)).max(0.0).sqrt()
    }

    /// Its thermal's own churn (`CHURN`), cell by cell (m/s, world): eddies
    /// half, a third and a sixth of its size (as the grid can hold them), in
    /// its cap and up its stem, as a stream function's curl.
    fn churn(&self, hv: &Hill) -> (Vec<f32>, Vec<f32>) {
        let (nx, ny, h, x0, y0) = (self.g.nx, self.g.ny, self.g.h, self.g.x0, self.g.y0);
        let a = hv.a.max(4.0 * h);
        let k = CHURN * hv.u.max(0.0) * crate::tune::spectacle(dft_sim::spectacle::Part::SmokeChurn);
        let oct: Vec<(f64, f64)> = [2.0, 3.0, 6.0].iter().filter_map(|f| {
            let l = a / f;
            if l < 2.5 * h { None } else { Some((l, k * (2.0 / f).cbrt())) }
        }).collect();
        let (up, side) = (hv.up, (-hv.up.1, hv.up.0));
        let base = self.base;
        let seed = self.seed ^ 0xC4A2;
        let t = self.t;
        let psi: Vec<f64> = (0..(nx + 1) * (ny + 1))
            .into_par_iter()
            .map(|kk| {
                let (x, y) = (x0 + (kk % (nx + 1)) as f64 * h, y0 + (kk / (nx + 1)) as f64 * h);
                let (dx, dy) = (x - hv.c.0, y - hv.c.1);
                let sx = (dx * side.0 + dy * side.1) / hv.wide.max(0.5);
                let z = dx * up.0 + dy * up.1;
                // (In its cap, and up its stem from the ground.)
                let cap = 1.0 - ((sx.hypot(z) / a - 1.1) / 0.7).clamp(0.0, 1.0);
                let zg = x * up.0 + y * up.1 - base;
                let stem = if z < 0.0 && zg > 0.0 { 1.0 - ((sx.abs() / a - 0.4) / 0.4).clamp(0.0, 1.0) } else { 0.0 };
                let m = cap.max(0.7 * stem);
                if m <= 0.0 {
                    return 0.0;
                }
                let m = m * m * (3.0 - 2.0 * m);
                m * oct.iter().enumerate().map(|(o, &(l, u))| {
                    let tu = t * u / l;
                    let n = value(seed ^ (o as u64 * 0x9E37), x / l + 0.5 * tu, y / l - 0.6 * tu) + value(seed ^ 0x3C ^ (o as u64 * 0x9E37), x / l - 0.7 * tu, y / l + 0.4 * tu) - 1.0;
                    u * l * n
                }).sum::<f64>()
            })
            .collect();
        let mut au = vec![0.0f32; nx * ny];
        let mut av = vec![0.0f32; nx * ny];
        au.par_chunks_mut(nx).zip(av.par_chunks_mut(nx)).enumerate().for_each(|(j, (ru, rv))| {
            for i in 0..nx {
                let c = |a: usize, b: usize| psi[a + b * (nx + 1)];
                ru[i] = (0.5 * ((c(i, j + 1) + c(i + 1, j + 1)) - (c(i, j) + c(i + 1, j))) / h) as f32;
                rv[i] = (-0.5 * ((c(i + 1, j) + c(i + 1, j + 1)) - (c(i, j) + c(i, j + 1))) / h) as f32;
            }
        });
        (au, av)
    }

    /// The body's wind at 1 km up (m/s).
    fn wind() -> f64 {
        WIND_1KM * crate::tune::spectacle(dft_sim::spectacle::Part::SmokeWind)
    }

    /// The body's wind `z` m over the ground (m/s).
    fn wind_at(z: f64) -> f64 {
        Self::wind() * (z.max(0.0) / 1000.0).powf(1.0 / 7.0)
    }

    /// How far through its break-up into the air it is at `t` (0 not
    /// started, 1 done).
    fn dispersing(&self, t: f64) -> f32 {
        self.disperse.map_or(0.0, |(from, over, _)| ((t - from) / over.max(1e-3)).clamp(0.0, 1.0) as f32)
    }

    /// The air's own wind through it as it breaks up (`ds` of the way), cell
    /// by cell (m/s, world): eddies the size of its `disperse` scale, turning
    /// over in some ten seconds and changing as they go, that stretch it into
    /// streaks and wisps (a stream function's curl, so they neither pile it
    /// up nor empty it); and a wind growing with height, shearing it over to
    /// one side.
    fn air_wind(&self, ds: f32) -> (Vec<f32>, Vec<f32>) {
        let (nx, ny, h, x0, y0) = (self.g.nx, self.g.ny, self.g.h, self.g.x0, self.g.y0);
        let (from, _, scale) = self.disperse.unwrap_or((0.0, 1.0, 100.0));
        let el = (self.t - from).max(0.0);
        // (Its own churn rules while it is a live thermal; the air's eddies
        // take over as it breaks up, up to their full strength over the
        // first third of it.)
        let ramp = (ds as f64 * 3.0).min(1.0);
        let stir = crate::tune::spectacle(dft_sim::spectacle::Part::SmokeStir);
        let seed = self.seed ^ 0xA1E5;
        // Eddies its own size, two and a half and five times smaller: each
        // turning at (eps L)^1/3 and changing as fast as it turns over.
        let oct: Vec<(f64, f64)> = [1.0, 2.5, 5.0].iter().map(|f| {
            let l = (scale / f).max(3.0 * h);
            (l, ramp * stir * (AIR_EPS * l).cbrt())
        }).collect();
        // Its stream function at the cells' corners, in m^2/s (its curl
        // neither piles the smoke up nor empties it).
        let psi: Vec<f64> = if ramp > 0.0 {
            (0..(nx + 1) * (ny + 1))
                .into_par_iter()
                .map(|k| {
                    let (x, y) = (x0 + (k % (nx + 1)) as f64 * h, y0 + (k / (nx + 1)) as f64 * h);
                    oct.iter().enumerate().map(|(o, &(l, u))| {
                        let tu = el * u / l;
                        let n = value(seed ^ (o as u64 * 0x9E37), x / l + 0.6 * tu, y / l - 0.4 * tu) + value(seed ^ 0x5A ^ (o as u64 * 0x9E37), x / l - 0.5 * tu, y / l + 0.7 * tu) - 1.0;
                        u * l * n
                    }).sum()
                })
                .collect()
        } else {
            Vec::new()
        };
        // Its wind, the body's: still at the ground, growing with height.
        let up = (self.up.0 as f64, self.up.1 as f64);
        let zc = self.base;
        let wind = Self::wind();
        let side = (-up.1, up.0);
        let mut au = vec![0.0f32; nx * ny];
        let mut av = vec![0.0f32; nx * ny];
        au.par_chunks_mut(nx).zip(av.par_chunks_mut(nx)).enumerate().for_each(|(j, (ru, rv))| {
            for i in 0..nx {
                let (dy, dx) = if psi.is_empty() {
                    (0.0, 0.0)
                } else {
                    let c = |a: usize, b: usize| psi[a + b * (nx + 1)];
                    (0.5 * ((c(i, j + 1) + c(i + 1, j + 1)) - (c(i, j) + c(i + 1, j))) / h, 0.5 * ((c(i + 1, j) + c(i + 1, j + 1)) - (c(i, j) + c(i, j + 1))) / h)
                };
                let (x, y) = (x0 + (i as f64 + 0.5) * h, y0 + (j as f64 + 0.5) * h);
                let z = (x * up.0 + y * up.1 - zc).max(0.0);
                let s = wind * (z / 1000.0).powf(1.0 / 7.0);
                ru[i] = (dy + s * side.0) as f32;
                rv[i] = (-dx + s * side.1) as f32;
            }
        });
        (au, av)
    }

    fn walls(&mut self, open: &(dyn Fn(i64, i64) -> bool + Sync)) {
        self.g.walls(open, &mut [&mut self.u, &mut self.v, &mut self.d, &mut self.show, &mut self.heat, &mut self.glow]);
    }

    fn walls_rows(&mut self, open: &(dyn Fn(i64, i64) -> bool + Sync), j0: usize, j1: usize) {
        self.g.walls_rows(open, &mut [&mut self.u, &mut self.v, &mut self.d, &mut self.show, &mut self.heat, &mut self.glow], j0, j1);
    }

    /// Pours a source in.
    fn inject(&mut self, s: &Source) {
        let r = s.r.max(self.g.h * 1.2);
        let (ia, ib) = ((((s.at.0 - r - self.g.x0) / self.g.h).floor() as i64).max(0), (((s.at.0 + r - self.g.x0) / self.g.h).ceil() as i64).min(self.g.nx as i64 - 1));
        let (ja, jb) = ((((s.at.1 - r - self.g.y0) / self.g.h).floor() as i64).max(0), (((s.at.1 + r - self.g.y0) / self.g.h).ceil() as i64).min(self.g.ny as i64 - 1));
        for j in ja..=jb {
            for i in ia..=ib {
                let k = i as usize + j as usize * self.g.nx;
                if self.g.solid[k] {
                    continue;
                }
                let (x, y) = (self.g.x0 + (i as f64 + 0.5) * self.g.h, self.g.y0 + (j as f64 + 0.5) * self.g.h);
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
                self.show[k] += s.dust * w * if s.knot { self.veil } else { 1.0 };
                // (Its heat as much as its dust carries: `heat` per dust is
                // how hot it is.)
                self.heat[k] += s.heat * s.dust * w;
                self.glow[k] += s.heat * s.dust * w;
                let f = w.min(1.0);
                self.u[k] += (s.vel.0 as f32 - self.u[k]) * f;
                self.v[k] += (s.vel.1 as f32 - self.v[k]) * f;
                // (Its lumpiness, picked up where it comes in: each puff its
                // own.)
                // (Mixed in as much as the smoke poured is of what is there:
                // a source that only pushes air, or pours a little each
                // frame into thick smoke, leaves its lumpiness be. Reset
                // wherever a source passed, a blast's cloud fed every frame
                // reshuffled its texture every quarter second: art critic,
                // 10 Dec.)
                let fl = if s.dust > 0.0 { (s.dust * w / self.d[k].max(1e-4)).min(1.0) * f } else { 0.0 };
                let n = value(self.seed ^ ((s.at.0 * 7.0 + s.at.1 * 3.0) as i64 as u64), x / (0.3 * r + 2.0), y / (0.3 * r + 2.0)) as f32;
                self.lump[k] += (n - self.lump[k]) * fl;
                self.tint[k] += (s.tint - self.tint[k]) * fl;
            }
        }
    }

    /// A knot's smoke laid into the shown gas where it is (its body as it
    /// stands, a ragged disc), its lumpiness from its own dice.
    fn hand_over(&mut self, at: (f64, f64), rr: f64, a: f32, heat: f32, seed: u64, tint: f32) {
        let r = rr.max(self.g.h * 1.5);
        let (ia, ib) = ((((at.0 - r - self.g.x0) / self.g.h).floor() as i64).max(0), (((at.0 + r - self.g.x0) / self.g.h).ceil() as i64).min(self.g.nx as i64 - 1));
        let (ja, jb) = ((((at.1 - r - self.g.y0) / self.g.h).floor() as i64).max(0), (((at.1 + r - self.g.y0) / self.g.h).ceil() as i64).min(self.g.ny as i64 - 1));
        for j in ja..=jb {
            for i in ia..=ib {
                let k = i as usize + j as usize * self.g.nx;
                if self.g.solid[k] {
                    continue;
                }
                let (x, y) = (self.g.x0 + (i as f64 + 0.5) * self.g.h, self.g.y0 + (j as f64 + 0.5) * self.g.h);
                let d = (x - at.0).hypot(y - at.1) / r;
                let n = value(seed ^ 0x4A0D, x / (0.4 * r + 2.0), y / (0.4 * r + 2.0));
                let q = ((1.0 + 0.4 * (n - 0.5) - d) * 2.0).clamp(0.0, 1.0) as f32;
                if q <= 0.0 {
                    continue;
                }
                // (All of it: capped at a stack of knots, most of a cap's
                // core was thrown away, and it went to one even thickness
                // (the accuracy critic, break-up round). Only its opacity
                // stops at opaque, as drawn.)
                let add = 2.6 * a * q;
                self.tint[k] += (tint - self.tint[k]) * (add / (self.show[k] + add).max(1e-4));
                self.show[k] += add;
                self.heat[k] += 0.3 * heat * a * q;
                self.lump[k] += (n as f32 - self.lump[k]) * (0.5 * q);
            }
        }
    }

    /// A chunk flying through: the gas shoved along with it and thinned
    /// where it passes (a hole torn behind it).
    fn stir(&mut self, at: (f64, f64), vel: (f64, f64), r: f64, dt: f32) {
        let r = r.max(self.g.h * 1.5);
        let (ci, cj) = (((at.0 - self.g.x0) / self.g.h) as i64, ((at.1 - self.g.y0) / self.g.h) as i64);
        let n = (r / self.g.h).ceil() as i64;
        for j in (cj - n).max(0)..=(cj + n).min(self.g.ny as i64 - 1) {
            for i in (ci - n).max(0)..=(ci + n).min(self.g.nx as i64 - 1) {
                let k = i as usize + j as usize * self.g.nx;
                if self.g.solid[k] {
                    continue;
                }
                let (x, y) = (self.g.x0 + (i as f64 + 0.5) * self.g.h, self.g.y0 + (j as f64 + 0.5) * self.g.h);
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
        let (nx, h) = (self.g.nx, self.g.h as f32);
        let up = self.up;
        let weight = WEIGHT * self.settle;
        // Heat lifts it, dust weighs it down; its wind dying; heat going;
        // dust thinning.
        let keep = (-self.drag * dt).exp();
        let cool = (-dt / COOL_S).exp();
        // (Breaking up into the air (`disperse`, Benjamin, 10 Dec: "it
        // eventually becomes homogenous, hangs in the air doing nothing, and
        // then just disappears"): spreading out of the slice into the air
        // in front and behind, which the slice can't show, so it thins,
        // more and more as it goes; its thin parts drop out of sight first.)
        let ds = self.dispersing(self.t);
        // (Spreading out of the slice as fast as it spreads across it, a
        // round cloud: thinned by how much wider it has grown since its
        // break-up began, its smoke all kept (the accuracy critic, break-up
        // round: it thinned twenty times while it widened one and a half).)
        let dil = if ds > 0.0 {
            let w = self.width();
            let was = self.widest;
            self.widest = if was > 0.0 { was.max(w) } else { w };
            if was > 0.0 { (was / self.widest) as f32 } else { 1.0 }
        } else {
            self.widest = 0.0;
            1.0
        };
        let thin = (-dt / self.thin_s).exp() * dil;
        let fade = (-dt / GLOW_S).exp();
        self.glow.par_iter_mut().for_each(|g| *g *= fade);
        {
            let solid = &self.g.solid;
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
        self.g.confine(&mut self.u, &mut self.v, &self.d, CURL, dt);
        // No wind into the ground beside a cell.
        self.g.stop_at_walls(&mut self.u, &mut self.v);
        // (Made incompressible, if its style asks: `Style::project`.)
        if self.project > 0 {
            self.g.project(&mut self.u, &mut self.v, self.project);
        }
        // Carried by its own wind (traced back along it), and swelling into
        // the air round it.
        // (Carried, all of it, by its frame's own motion as well (`carry`: a
        // blast's cloud rising as a body), its wind its own churn within it.)
        let (cu, cv) = if self.hill.is_some() { (0.0, 0.0) } else { self.carry };
        // (Breaking up, it is torn by the air's own eddies and sheared by
        // its winds (`air_wind`), and its thermal's roll dies away.)
        // (The body's wind on it from the start, not only as it breaks up;
        // its thermal's roll kept as long as it rises (the accuracy critic,
        // break-up round).)
        let mut amb = Some(self.air_wind(ds));
        if let (Some(hv), Some(a)) = (self.hill, amb.as_mut()) {
            let (cu_, cv_) = self.churn(&hv);
            a.0.iter_mut().zip(cu_).for_each(|(x, y)| *x += y);
            a.1.iter_mut().zip(cv_).for_each(|(x, y)| *x += y);
        }
        let hk = 1.0;
        // (Its thermal carried with the wind at its middle's height: held
        // still while the wind blew its smoke through it, its cap was blown
        // out of its own roll into a hook. Its middle as given has been
        // moved by `drift` already: `plume::drift`.)
        if let Some(hv) = self.hill {
            let (ux, uy) = (up.0 as f64, up.1 as f64);
            let z = hv.c.0 * ux + hv.c.1 * uy - self.base;
            let w = Self::wind_at(z) * dt as f64;
            self.drift = (self.drift.0 - uy * w, self.drift.1 + ux * w);
        }
        let (wu, wv): (std::borrow::Cow<[f32]>, std::borrow::Cow<[f32]>) = if self.hill.is_some() || amb.is_some() {
            // (Its own wind plus a rising thermal's: a Hill's vortex.)
            let (x0, y0, hh, nx) = (self.g.x0, self.g.y0, self.g.h, self.g.nx);
            let hill = self.hill;
            let field: Vec<(f32, f32)> = (0..self.g.n())
                .into_par_iter()
                .map(|k| {
                    let (x, y) = (x0 + ((k % nx) as f64 + 0.5) * hh, y0 + ((k / nx) as f64 + 0.5) * hh);
                    let w = hill.map_or((0.0, 0.0), |hv| hv.at((x, y)));
                    let a = amb.as_ref().map_or((0.0, 0.0), |a| (a.0[k], a.1[k]));
                    ((w.0 * hk) as f32 + a.0 + cu, (w.1 * hk) as f32 + a.1 + cv)
                })
                .collect();
            (std::borrow::Cow::Owned(self.u.iter().zip(&field).map(|(x, f)| x + f.0).collect()), std::borrow::Cow::Owned(self.v.iter().zip(&field).map(|(x, f)| x + f.1).collect()))
        } else if cu == 0.0 && cv == 0.0 {
            (std::borrow::Cow::Borrowed(&self.u[..]), std::borrow::Cow::Borrowed(&self.v[..]))
        } else {
            (std::borrow::Cow::Owned(self.u.iter().map(|x| x + cu).collect()), std::borrow::Cow::Owned(self.v.iter().map(|x| x + cv).collect()))
        };
        // (A carried plume takes nothing from the ground it is carried
        // away from: counted as its own there, the cells over the ground
        // kept their smoke as the frame rose, a column standing on it.)
        let own = cu == 0.0 && cv == 0.0;
        // (Its grain's carried coordinates, from the break-up on, carried
        // by the same winds as its gas.)
        if ds > 0.0 || self.billow > 0.0 {
            if self.grain.is_none() {
                let (x0, y0, hh, nx) = (self.g.x0, self.g.y0, self.g.h, self.g.nx);
                let n = self.g.n();
                let (c0, c1) = self.carried;
                self.grain = Some(((0..n).map(|k| (x0 + ((k % nx) as f64 + 0.5) * hh - c0) as f32).collect(), (0..n).map(|k| (y0 + ((k / nx) as f64 + 0.5) * hh - c1) as f32).collect()));
            }
            if let Some((gx, gy)) = &self.grain {
                let mut g2 = self.g.advect_all(&[(gx, true, true), (gy, true, true)], &wu, &wv, dt);
                let ny = g2.pop().unwrap();
                let nx_ = g2.pop().unwrap();
                self.grain = Some((nx_, ny));
            }
            if let Some((gx, gy)) = self.grain.as_ref().filter(|_| ds > 0.0) {
                let lt = self.disperse.map_or(100.0, |d| d.2) / 3.0;
                let seed = self.seed;
                let raw: Vec<f32> = gx.par_iter().zip(gy.par_iter()).map(|(&ax, &ay)| {
                    let (ax, ay) = (ax as f64, ay as f64);
                    (0.65 * value(seed ^ 0x7EA2, ax / lt, ay / lt) + 0.35 * value(seed ^ 0x7EA3, 2.3 * ax / lt, 2.3 * ay / lt)) as f32
                }).collect();
                let (nx_, ny_) = (self.g.nx, self.g.ny);
                self.tear = (0..nx_ * ny_).into_par_iter().map(|k| {
                    let (i, j) = (k % nx_, k / nx_);
                    let mut m = raw[k];
                    if i > 0 { m = m.min(raw[k - 1]); }
                    if i + 1 < nx_ { m = m.min(raw[k + 1]); }
                    if j > 0 { m = m.min(raw[k - nx_]); }
                    if j + 1 < ny_ { m = m.min(raw[k + nx_]); }
                    m
                }).collect();
            }
        } else {
            self.grain = None;
            self.tear = Vec::new();
        }
        let mut all = self.g.advect_all(&[(&self.u, false, false), (&self.v, false, false), (&self.d, own, false), (&self.heat, own, false), (&self.glow, own, false), (&self.lump, true, true), (&self.show, own, false), (&self.tint, true, true)], &wu, &wv, dt);
        let mut nt = all.pop().unwrap();
        let mut ns = all.pop().unwrap();
        let mut nl = all.pop().unwrap();
        let ng = all.pop().unwrap();
        let nh = all.pop().unwrap();
        let nd = all.pop().unwrap();
        let nv = all.pop().unwrap();
        let nu = all.pop().unwrap();
        self.g.keep_where_thin(&mut nl, &self.lump, &nd);
        self.g.keep_where_thin(&mut nt, &self.tint, &nd);
        // (Rock dust mixing into the soot as it rises: `Style::tint_fade_s`.)
        if self.tint_fade > 0.0 {
            let k = (-dt / self.tint_fade).exp();
            for x in nt.iter_mut() {
                *x *= k;
            }
        }
        self.tint = nt;
        for x in ns.iter_mut() {
            *x *= thin;
        }
        let dm = (SPREAD * dt / (h * h)).min(0.2);
        self.d = self.g.spread(&nd, dm);
        self.heat = self.g.spread(&nh, dm);
        self.glow = self.g.spread(&ng, dm);
        self.show = self.g.spread(&ns, dm);
        // The beam's channel: the air it heats shoving the smoke aside.
        if let Some((entry, way, bw, kc)) = self.channel {
            let half = 2.0 * bw + 3.0 * self.g.h;
            let push = (32.0 + 1.0 * bw) as f32 * kc as f32;
            let (x0, y0, hh) = (self.g.x0, self.g.y0, self.g.h);
            let solid = &self.g.solid;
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
        let (x0, y0) = (self.g.x0, self.g.y0);
        let me_u = self.u.clone();
        let me_v = self.v.clone();
        let sampler = |f: &[f32], p: (f64, f64)| self.sample(f, ((p.0 - x0) / self.g.h) as f32, ((p.1 - y0) / self.g.h) as f32, 0.0);
        // (And the air's eddies and winds, breaking up.)
        let moves: Vec<(f64, f64)> = self.knots.iter().map(|kn| {
            let aw = amb.as_ref().map_or((0.0, 0.0), |a| (sampler(&a.0, kn.p) as f64, sampler(&a.1, kn.p) as f64));
            (sampler(&me_u, kn.p) as f64 + aw.0, sampler(&me_v, kn.p) as f64 + aw.1)
        }).collect();
        let (upx, upy) = (self.up.0 as f64, self.up.1 as f64);
        let carry = if self.hill.is_some() { (0.0, 0.0) } else { self.carry };
        let hill = self.hill;
        let tint_fade = self.tint_fade;
        let (sx, sy) = (-upy, upx);
        let centre = self.channel.map(|c| c.0);
        let t_now = self.t;
        let (nx_, ny_, hh_) = (self.g.nx, self.g.ny, self.g.h);
        let solid_at = |p: (f64, f64)| -> bool {
            let (i, j) = (((p.0 - x0) / hh_) as i64, ((p.1 - y0) / hh_) as i64);
            i >= 0 && j >= 0 && (i as usize) < nx_ && (j as usize) < ny_ && self.g.solid[i as usize + j as usize * nx_]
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
            if tint_fade > 0.0 {
                kn.tint *= (-dt / tint_fade).exp();
            }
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
            // (Laden with rock, it falls out of a carried frame: dirt rain.)
            // (In proportion: a dust knot lags its cloud and drips from it
            // rather than parking under it; art critic, round three.)
            let cf = 1.0 - (kn.load as f64).powi(2).min(1.0);
            let hw = hill.map_or((0.0, 0.0), |hv| { let w = hv.at(kn.p); (w.0 * hk, w.1 * hk) });
            kn.dust *= dil;
            let (mu, mv) = (u + upx * kn.w_own + sx * kn.run + cf * (carry.0 as f64 + hw.0), v + upy * kn.w_own + sy * kn.run + cf * (carry.1 as f64 + hw.1));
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
/// Pours `sources` into beam `id`'s plume and steps it (see `feed_on`), on
/// the drawing pool: on the global pool its parallel loops took threads
/// from the simulation (performance sub-milestone, 10 Dec).
#[allow(clippy::too_many_arguments)]
pub fn feed(id: u64, mouth: (f64, f64), reach: f64, now: f64, sources: &[Source], stirs: &[((f64, f64), (f64, f64), f64)], settle: f32, channel: Option<((f64, f64), (f64, f64), f64, f64)>, open: &(dyn Fn(i64, i64) -> bool + Sync)) {
    // (Into the smoke module when it is on: its sources as sources, the
    // chunks stirring it as bodies through the air. `smoke_plume_k`: the
    // concentration (kg/m³) a source's dust stands for; its heat as kelvin.)
    if crate::smoke::on() {
        let k = crate::tune::screen("smoke_plume_k", 0.001) as f32;
        for s in sources {
            crate::smoke::source(crate::smoke::Source {
                at: s.at,
                r: s.r.max(3.0),
                dust: k * s.dust * s.tint,
                soot: k * s.dust * (1.0 - s.tint),
                steam: 0.0,
                heat: s.heat * 1500.0,
                vel: (s.vel.0 as f32, s.vel.1 as f32),
                take: 0.5,
                size: reach,
            });
        }
        for &(at, vel, r) in stirs {
            crate::smoke::mover(crate::smoke::Mover { at, r: r.max(2.0), vel: (vel.0 as f32, vel.1 as f32), rate: 4.0 });
        }
        let _ = (id, mouth, now, settle, channel, open);
        return;
    }
    crate::sim::on_draw_pool(|| feed_on(id, mouth, reach, now, sources, stirs, settle, channel, open))
}

#[allow(clippy::too_many_arguments)]
fn feed_on(id: u64, mouth: (f64, f64), reach: f64, now: f64, sources: &[Source], stirs: &[((f64, f64), (f64, f64), f64)], settle: f32, channel: Option<((f64, f64), (f64, f64), f64, f64)>, open: &(dyn Fn(i64, i64) -> bool + Sync)) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    reclaim(&mut ps);
    // (Out being stepped: what is poured in waits for it; the rest is told
    // again next frame.)
    if OUT.lock().unwrap_or_else(|e| e.into_inner()).contains_key(&id) {
        INBOX.lock().unwrap_or_else(|e| e.into_inner()).entry(id).or_default().sources.extend_from_slice(sources);
        return;
    }
    ps.retain(|_, p| now - p.fed_t < 60.0 && now >= p.t - 1.0);
    // (All the plumes' knots together kept to KNOTS_MOST: over it, this
    // one's hand over sooner; perf, 10 Dec.)
    let crowded = ps.values().map(|q| q.knots.len()).sum::<usize>() > KNOTS_MOST;
    // (Out of sight, stepped half as often; perf, 10 Dec.)
    let seen = {
        let vw = *VIEW.lock().unwrap_or_else(|e| e.into_inner());
        vw.is_none_or(|(l, b, r, t)| {
            let (mx, my) = (0.5 * (r - l), 0.5 * (t - b));
            ps.get(&id).is_none_or(|q| q.g.x0 < r + mx && q.g.x0 + q.g.nx as f64 * q.g.h > l - mx && q.g.y0 < t + my && q.g.y0 + q.g.ny as f64 * q.g.h > b - my)
        })
    };
    let step_s = if seen { STEP_S } else { 2.0 * STEP_S };
    let p = ps.entry(id).or_insert_with(|| Plume::new(id, mouth, reach, now));
    p.settle = settle;
    p.channel = channel;
    if !sources.is_empty() {
        p.fed_t = now;
    }
    // (Far behind (a second), it starts again from now; nearer, it catches
    // up with longer steps, never losing the time: accuracy critic, 10 Dec,
    // dropping half a second left a cloud younger than its blast.)
    if now - p.t > 1.0 {
        p.t = now - 1.0;
        crate::fluid::note_reset(0);
    }
    crate::fluid::note_lag(0, now - p.t);
    let inbox: Vec<Source> = INBOX.lock().unwrap_or_else(|e| e.into_inner()).remove(&id).map(|b| b.sources).unwrap_or_default();
    let sources: Vec<Source> = inbox.into_iter().chain(sources.iter().copied()).collect();
    let sources = &sources[..];
    for s in sources.iter().filter(|s| s.knot) {
        if p.knots.len() < 400 {
            let k = p.knots.len() as u64;
            p.knots.push(Knot { p: s.at, r0: (s.r * p.knot_r).min(30.0), travel: 0.0, dust: s.dust, heat: s.heat, born: now, life: 13.0f64.max(p.knot_own + 1.0), seed: p.seed ^ (k << 12) ^ ((now * 10.0) as u64), vel: s.vel, load: s.load, w_own: 0.0, run: 0.0, tint: s.tint, handed: 0.0 });
        }
    }
    // (A knot is its own body while young and churning; after KNOT_OWN_S it
    // hands its smoke to the fluid's shown gas and is no longer drawn on
    // its own: a level of detail, as old smoke is diffuse anyway; perf.)
    let mut handed = Vec::new();
    let own = p.knot_own;
    // (Knots cost by their area at the ground's grain: over the plume's
    // budget, the oldest, the biggest, hand over first, newest kept; perf,
    // 10 Dec.)
    // (By place in the list, not birth time: a blast's knots are all born
    // in one instant.)
    let over = if p.knot_area > 0.0 {
        let mut sum = 0.0;
        let mut cut = 0usize;
        for (i, k) in p.knots.iter().enumerate().rev() {
            let rr = k.r0 * (1.0 + (now - k.born) / 4.0).powf(0.45) + p.grow * k.travel;
            sum += (2.8 * rr) * (2.8 * rr);
            if sum > p.knot_area {
                cut = i + 1;
                break;
            }
        }
        cut
    } else {
        0
    };
    // (A blast's cloud hands each knot to the gas across its last two
    // seconds as a body: handed at once, its stem lost 84% of its dark core
    // in a frame; cinematic critic, round five.)
    if p.shade_steps {
        let own_k = if crowded { 0.5 * own } else { own };
        let mut part = Vec::new();
        for k in p.knots.iter_mut() {
            let ht = (((now - k.born) - (own_k - HAND_S)) / HAND_S).clamp(0.0, 1.0) as f32;
            if ht < 1.0 && ht > k.handed + 0.05 {
                part.push((*k, ht - k.handed));
                k.handed = ht;
            }
        }
        for (k, f) in part {
            let age = now - k.born;
            let rr = k.r0 * (1.0 + age / 4.0).powf(0.45) + p.grow * k.travel;
            let a = knot_a(&k, age, p.shade_steps);
            p.hand_over(k.p, rr, a * f, k.heat * (-(age / 6.0) as f32).exp(), k.seed, k.tint);
        }
    }
    let mut idx = 0usize;
    p.knots.retain(|k| {
        idx += 1;
        if now - k.born >= if crowded { 0.5 * own } else { own } || idx <= over {
            handed.push(*k);
            false
        } else {
            now - k.born < k.life
        }
    });
    for k in handed {
        let age = now - k.born;
        let rr = k.r0 * (1.0 + age / 4.0).powf(0.45) + p.grow * k.travel;
        let a = knot_a(&k, age, p.shade_steps);
        p.hand_over(k.p, rr, a * (1.0 - k.handed), k.heat * (-(age / 6.0) as f32).exp(), k.seed, k.tint);
    }
    // (Stepped 20 times a second, not every frame: the fluid is coarse and
    // slow beside the frame rate; perf, 9 Dec.)
    for s in sources {
        p.inject(s);
    }
    let behind = now - p.t;
    if behind < step_s {
        return;
    }
    // (Its walls whole at first and after a jump in the clock; then a
    // slice of rows each step, all of them every WALL_SLICES steps (half a
    // second): all at once every half second, a 7 ms frame in a 10 Mt blast
    // seen close in; performance sub-milestone, 10 Dec.)
    {
        let tw = std::time::Instant::now();
        if p.walls_t == f64::NEG_INFINITY || p.walls_t > now || now - p.walls_t > 1.0 {
            p.walls(open);
            p.walls_row = 0;
        } else {
            let ny = p.g.ny;
            let per = ny.div_ceil(WALL_SLICES);
            let j0 = p.walls_row;
            p.walls_rows(open, j0, j0 + per);
            p.walls_row = if j0 + per >= ny { 0 } else { j0 + per };
        }
        p.walls_t = now;
        prof(0, tw);
    }
    // (At most three steps a job, longer ones when behind, up to three of
    // its own: caught up a step at a time, a plume behind took ten steps in
    // one frame and fell further behind (performance critic, 10 Dec).)
    // (Its own step, never lengthened: further behind, it is shown late,
    // and that logged (fluid::note_lag), not stepped coarser, which smoothed
    // its churn and made how fast it rose hang on how busy the PC was: the
    // accuracy and cinematic critics, 11 Dec.)
    let n = ((behind / step_s).floor() as usize).clamp(1, 3);
    let dt = step_s as f32;
    // Out of the map, stepped on the drawing pool; its picture meanwhile in
    // its ghost.
    let Some(mut p) = ps.remove(&id) else { return };
    let g = Ghost { pic: p.pic.clone(), runs: std::mem::take(&mut p.runs), runs_ver: p.runs_ver, recs: std::mem::take(&mut p.recs), carry: p.carry, t: p.t, drift: p.drift, m: p.runs_key.1 };
    OUT.lock().unwrap_or_else(|e| e.into_inner()).insert(id, g);
    drop(ps);
    let stirs = stirs.to_vec();
    let ctx = PAINT_CTX.lock().unwrap_or_else(|e| e.into_inner()).get(&id).cloned();
    let ground = GROUND.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let light = crate::fx::LIGHT.lock().unwrap().clone();
    crate::sim::job_pool().spawn(move || {
        for _ in 0..n {
            for &(at, vel, r) in &stirs {
                p.stir(at, vel, r, dt);
            }
            let ts = std::time::Instant::now();
            p.step(dt);
            p.carried = (p.carried.0 + (p.carry.0 * dt) as f64, p.carried.1 + (p.carry.1 * dt) as f64);
            prof(1, ts);
            p.t += dt as f64;
        }
        // (Its light from the sky too, off the frame: on the frame after a
        // step it was most of a dust fluid's drawing.)
        if p.shade_steps {
            let tl = std::time::Instant::now();
            p.ensure_sky_order();
            p.sky = p.sky_light(p.t);
            p.sky_t = p.t;
            prof(2, tl);
        }
        // (And its picture, for the view it was last drawn in: painted on
        // the frame after its step, a plume's blocks were most of that
        // frame's work. If the view has moved on by then, the frame paints
        // it again as before.)
        if let (Some(ctx), Some(h)) = (ctx, ground) {
            let under = |x: f64, y: f64| under_heights(&h, x, y);
            let pt = p.t;
            let _ = paint_plume(&mut p, &ctx.v, ctx.grid, pt, &under, &ctx.shafts, &ctx.flashes, &light);
        }
        DONE.lock().unwrap_or_else(|e| e.into_inner()).push((id, p));
    });
}

/// Plume `id`'s smoke colours once cooled (an explosive's soot, rock dust).
pub fn style(id: u64, st: Style) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = ps.get_mut(&id) {
        p.pal = st.pal;
        p.knot_own = st.knot_own_s;
        p.drag = st.drag;
        p.stretch = st.stretch;
        p.grow = st.grow;
        p.thin_s = st.thin_s;
        p.knot_cool = st.knot_cool_s;
        p.tone = st.tone;
        p.project = st.project;
        p.shade_steps = st.shade_steps;
        p.tint_fade = st.tint_fade_s;
        p.knot_area = st.knot_area_m2;
        p.knot_r = st.knot_r;
        p.veil = st.veil;
    }
}

/// How a plume looks and moves (`style`); the default is the ion cannon's.
#[derive(Clone, Copy)]
pub struct Style {
    /// Its smoke's colours once cooled.
    pub pal: &'static crate::look::Palette,
    /// How long its knots are drawn as bodies of their own (s).
    pub knot_own_s: f64,
    /// How quickly its wind dies (a share a second).
    pub drag: f32,
    /// How much its knots stretch along their way (1 the ion's).
    pub stretch: f64,
    /// How much a knot grows with the way it has come (a share of it).
    pub grow: f64,
    /// How quickly its smoke thins out (s).
    pub thin_s: f32,
    /// How quickly a knot's fire cools (s).
    pub knot_cool_s: f32,
    /// Where on its palette its cooled smoke sits (0.52 the ion's).
    pub tone: f64,
    /// Jacobi passes of a pressure solve each step (0: none, the ion's).
    pub project: usize,
    /// Shaded by its palette's steps and broken into holes as it fades.
    pub shade_steps: bool,
    /// How quickly its rock dust mixes into its soot (s; 0 never).
    pub tint_fade_s: f32,
    /// Its knots' area budget (m², 0 none): over it the oldest hand over to
    /// the gas; perf.
    pub knot_area_m2: f64,
    /// A knot's body as a share of its source's size, and the share of its
    /// smoke laid round it as gas.
    pub knot_r: f64,
    pub veil: f32,
}

impl Default for Style {
    fn default() -> Self {
        Style { pal: &DUST, knot_own_s: KNOT_OWN_S, drag: DRAG, stretch: 1.0, grow: 0.12, thin_s: THIN_S, knot_cool_s: 1.6, tone: 0.52, project: 0, shade_steps: false, tint_fade_s: 0.0, knot_area_m2: 0.0, knot_r: 0.22, veil: 0.12 }
    }
}

/// Plume `id`'s frame moving at `vel` (m/s): a blast's cloud rising as a
/// body at its thermal's rise, the fluid churning and rolling within it.
pub fn carry(id: u64, vel: (f64, f64)) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = ps.get_mut(&id) {
        p.carry = (vel.0 as f32, vel.1 as f32);
    }
}

/// A rising thermal's flow, Hill's spherical vortex (Batchelor 1967,
/// §7.2), in the slice through its axis: a sphere of radius `a` (widened
/// sideways by `wide`) rising at `u` along `up`, centred at `c`. Inside, its
/// gas rolls round a ring: up its middle, out over its crown, down its
/// sides, in under it, so a cloud stays one body and rolls of itself;
/// outside, the air is pushed aside as by a moving sphere, falling off as
/// the cube of the distance, so the air near the ground stays still but
/// for an updraft along its axis, which feeds its stem.
#[derive(Clone, Copy)]
pub struct Hill {
    pub c: (f64, f64),
    pub a: f64,
    pub wide: f64,
    pub u: f64,
    pub up: (f64, f64),
}

impl Hill {
    /// Its flow at world point `p` (m/s, world).
    pub fn at(&self, p: (f64, f64)) -> (f64, f64) {
        let side = (-self.up.1, self.up.0);
        let (dx, dy) = (p.0 - self.c.0, p.1 - self.c.1);
        let x = (dx * side.0 + dy * side.1) / self.wide.max(0.2);
        let z = dx * self.up.0 + dy * self.up.1;
        let r = x.abs();
        let a = self.a.max(1.0);
        let rr2 = r * r + z * z;
        let (ur, uz) = if rr2 < a * a {
            // Inside (in its own frame, then plus its rise).
            // (Its roll slowed to ROLL of Hill's (Benjamin, 10 Dec: "the
            // smoke movement is way too fast within the cloud"); its rise
            // kept.)
            (ROLL * 1.5 * self.u * r * z / (a * a), ROLL * 1.5 * self.u * (1.0 - (2.0 * r * r + z * z) / (a * a)) + self.u)
        } else {
            let rr = rr2.sqrt();
            let k = self.u * a.powi(3) / rr.powi(3);
            (1.5 * k * r * z / rr2, k * (1.0 - 1.5 * r * r / rr2))
        };
        let ux = ur * x.signum() * self.wide.max(0.2);
        (side.0 * ux + self.up.0 * uz, side.1 * ux + self.up.1 * uz)
    }
}

/// Plume `id` lifted by a rising thermal's flow (`Hill`), or not.
pub fn hill(id: u64, h: Option<Hill>) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = ps.get_mut(&id) {
        if let Some(hv) = h {
            p.billow = hv.a;
        }
        p.hill = h;
    }
}

/// Plume `id`'s billows `l` m across (a blast cloud's take its thermal's
/// size from `hill`; a plume with none, this).
pub fn billow(id: u64, l: f64) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = ps.get_mut(&id) {
        p.billow = l;
    }
}

/// How far the body's wind has carried plume `id`'s thermal sideways (m,
/// world): what it pours in at its thermal's middle goes there too.
pub fn drift(id: u64) -> (f64, f64) {
    let ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    match ps.get(&id) {
        Some(p) => p.drift,
        None => OUT.lock().unwrap_or_else(|e| e.into_inner()).get(&id).map_or((0.0, 0.0), |g| g.drift),
    }
}

/// Plume `id`'s smoke fading into space from `from` to `to` m from the
/// body's middle.
pub fn space(id: u64, from: f64, to: f64) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = ps.get_mut(&id) {
        p.space = Some((from, to));
    }
}

/// Plume `id` breaking up into the air from game time `from`, over `over` s,
/// torn by eddies some `scale` m across: thinning as it spreads out of the
/// slice, stretched into streaks and wisps, sheared over by the wind, its
/// thin parts going first, until nothing is left to see (Benjamin, 10 Dec:
/// "an expiration where it disseminates into the atmosphere").
pub fn disperse(id: u64, from: f64, over: f64, scale: f64) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = ps.get_mut(&id) {
        p.disperse = Some((from, over, scale));
    }
}

/// How much of plume `id` is drawn (0 to 1), as its blast's cloud fades.
pub fn fade(id: u64, a: f32) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = ps.get_mut(&id) {
        p.fade = a.clamp(0.0, 1.0);
    }
}

/// How thick beam `id`'s plume is at `p` (0 none; about 0.15 its edge).
pub fn density(id: u64, p: (f64, f64)) -> f32 {
    let ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    ps.get(&id).map_or(0.0, |pl| pl.at(&pl.d, p))
}

/// How much of beam `id`'s plume is drawn at `p` as gas and knots' veil
/// (what shows; `density` runs ahead of it).
pub fn shown(id: u64, p: (f64, f64)) -> f32 {
    let ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    ps.get(&id).map_or(0.0, |pl| {
        let near = pl.knots.iter().any(|k| (k.p.0 - p.0).hypot(k.p.1 - p.1) < k.r0 * 2.0 + pl.grow * k.travel);
        pl.at(&pl.show, p) + if near { 1.0 } else { 0.0 }
    })
}

/// A light in the plume besides the beams: a lightning bolt's path (from,
/// to) and its strength this frame.
pub type Flash = ((f64, f64), (f64, f64), f32);

/// Paints every plume, lit by `shafts` and `flashes`, cut off by the ground
/// (`under`). At `now`.
pub fn draw(v: &View, grid: f64, now: f64, under: &(dyn Fn(f64, f64) -> bool + Sync), shafts: &[Shaft], flashes: &[Flash], ids: &[u64]) {
    // (On the calling thread: rects' queues are the thread's own, so run on
    // a pool thread its blocks were never sent and piled up, 2.6 GiB in a
    // minute; 10 Dec. Its parallel loops go to the pool by themselves.)
    draw_on(v, grid, now, under, shafts, flashes, ids)
}

/// What `paint_plume` did.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Painted {
    /// Nothing of it to draw in the view.
    Skip,
    /// Its picture as it was: to send again.
    Cached,
    /// Painted anew: to send.
    New,
}

/// Paints plume `p` for view `v` (its picture's runs and key, see `draw`):
/// on the frame, or in its step's job, off the frame, for the view last
/// drawn (performance sub-milestone, 10 Dec).
#[allow(clippy::too_many_arguments)]
fn paint_plume(p: &mut Plume, v: &View, grid: f64, now: f64, under: &(dyn Fn(f64, f64) -> bool + Sync), shafts: &[Shaft], flashes: &[Flash], light: &Option<std::sync::Arc<crate::fx::LightField>>) -> Painted {
    let (l, b, r, t) = v.bounds();
    {
        let (px1, py1) = (p.g.x0 + p.g.nx as f64 * p.g.h, p.g.y0 + p.g.ny as f64 * p.g.h);
        if p.g.x0.max(l) >= px1.min(r) || p.g.y0.max(b) >= py1.min(t) {
            return Painted::Skip;
        }
        // (Worked out over the view and a margin round it, in steps of 64
        // blocks, so a small pan or a shake doesn't make it work it all out
        // again.)
        let g0 = grid.max(1.0);
        let q = 64.0 * g0;
        let (mx, my) = (0.3 * (r - l), 0.3 * (t - b));
        let vb = (((l - mx) / q).floor() * q, ((b - my) / q).floor() * q, ((r + mx) / q).ceil() * q, ((t + my) / q).ceil() * q);
        let bb = (p.g.x0.max(vb.0), p.g.y0.max(vb.1), px1.min(vb.2), py1.min(vb.3));
        if bb.2 <= bb.0 || bb.3 <= bb.1 {
            return Painted::Skip;
        }
        let key = (p.t, g0, (vb.0 / q) as i64, (vb.1 / q) as i64, (vb.2 / q) as i64, (vb.3 / q) as i64);
        if key == p.runs_key {
            return Painted::Cached;
        }
        p.runs_key = key;
        let (nx, ny, h) = (p.g.nx, p.g.ny, p.g.h);
        if p.shade_steps && p.sky_order.len() != nx * ny {
            let (ux, uy) = (p.up.0 as f64, p.up.1 as f64);
            let proj = |k: usize| ((k % nx) as f64) * ux + ((k / nx) as f64) * uy;
            let mut order: Vec<u32> = (0..(nx * ny) as u32).collect();
            order.sort_unstable_by(|&a, &b| proj(b as usize).total_cmp(&proj(a as usize)));
            p.sky_order = order;
        }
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
            let n = ((1.8 * (px1 - p.g.x0 + py1 - p.g.y0)) / h) as i64;
            for k in 0..n {
                let d = k as f64 * 0.5 * h;
                let q = (sh.entry.0 - sh.way.0 * d, sh.entry.1 - sh.way.1 * d);
                let (i, j) = (((q.0 - p.g.x0) / h) as i64, ((q.1 - p.g.y0) / h) as i64);
                if i < 0 || j < 0 || i >= nx as i64 || j >= ny as i64 {
                    continue;
                }
                let half = ((0.5 * sh.w / h).floor() as i64).max(0);
                let side = (-sh.way.1, sh.way.0);
                for o in -half..=half {
                    let (ii, jj) = (((q.0 + side.0 * o as f64 * h - p.g.x0) / h) as i64, ((q.1 + side.1 * o as f64 * h - p.g.y0) / h) as i64);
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
                for q in [(sh.entry.0, sh.entry.1), (sh.entry.0 - sh.way.0 * 4.0 * (p.g.nx + p.g.ny) as f64 * h, sh.entry.1 - sh.way.1 * 4.0 * (p.g.nx + p.g.ny) as f64 * h)] {
                    let (i, j) = (((q.0 - p.g.x0) / h) as i64, ((q.1 - p.g.y0) / h) as i64);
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
                    if p.g.solid[k] {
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
                    let (i, j) = (((q.0 - p.g.x0) / h) as i64, ((q.1 - p.g.y0) / h) as i64);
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
                        if p.g.solid[k] || p.d[k] < 0.05 {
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
        // (A blast's cloud lit from the sky: light carried down along its
        // up through its own density, knots and all, dimmed by how much
        // there is over each cell, scaled to the cloud's own size: lit tops,
        // shadowed undersides, lighter thin edges, dark pockets; the art
        // critic's challenge, round four.)
        let tsky = std::time::Instant::now();
        // (Worked out in its step's job, off the frame, when it can be;
        // performance sub-milestone, 10 Dec.)
        let sky: Vec<f32> = if p.sky_t == p.t && p.sky.len() == p.g.n() { p.sky.clone() } else { p.sky_light(now) };
        prof(2, tsky);
        // (The smoke over each fluid cell, once a frame, not per block.)
        let over_cell: Vec<f32> = {
            let upc = (p.up.0 as f64, p.up.1 as f64);
            // (A blast's cloud looks over itself by its own size, not fixed
            // metres: a big one went one flat colour; art critic, round four.)
            let over_k = if p.shade_steps { (p.g.ny.max(p.g.nx) as f64 * p.g.h / 1500.0).max(1.0) } else { 1.0 };
            (0..nx * ny)
                .into_par_iter()
                .map(|k| {
                    // (A blast's cloud is lit by `sky` instead.)
                    if p.shade_steps || (p.d[k] < 0.01 && p.show[k] < 0.01) {
                        return 0.0;
                    }
                    let (x, y) = (p.g.x0 + ((k % nx) as f64 + 0.5) * h, p.g.y0 + ((k / nx) as f64 + 0.5) * h);
                    [12.0, 45.0, 140.0].iter().map(|&o| o * over_k).map(|o| ((p.at(&p.d, (x + upc.0 * o, y + upc.1 * o)) + p.at(&p.show, (x + upc.0 * o, y + upc.1 * o))) * 0.15).min(1.0)).sum::<f32>() / 3.0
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
            let e = 1.4 * 2.8 * (k.r0 * (1.0 + age / 4.0).powf(0.45) + p.grow * k.travel);
            sb = (sb.0.min(k.p.0 - e), sb.1.min(k.p.1 - e), sb.2.max(k.p.0 + e), sb.3.max(k.p.1 + e));
        }
        for j in 0..ny {
            for i in 0..nx {
                if p.show[i + j * nx] > 0.03 {
                    let (x, y) = (p.g.x0 + i as f64 * h, p.g.y0 + j as f64 * h);
                    sb = (sb.0.min(x), sb.1.min(y), sb.2.max(x + h), sb.3.max(y + h));
                }
            }
        }
        let bb = (bb.0.max(sb.0), bb.1.max(sb.1), bb.2.min(sb.2), bb.3.min(sb.3));
        if bb.2 <= bb.0 || bb.3 <= bb.1 {
            pm.runs.clear();
            return Painted::Skip;
        }
        // (Always the ground's grain: no doubling mid-shot as the smoke
        // grows: art critic, round fourteen.)
        let m = g0;
        let gpu = crate::tune::screen("fluid_gpu", 1.0) > 0.5;
        let (i0, i1) = ((bb.0 / m).floor() as i64, (bb.2 / m).ceil() as i64);
        let (j0, j1) = ((bb.1 / m).floor() as i64, (bb.3 / m).ceil() as i64);
        let (bw, bh) = ((i1 - i0 + 1) as usize, (j1 - j0 + 1) as usize);
        let up = (p.up.0 as f64, p.up.1 as f64);
        let side = (-up.1, up.0);
        // (Each knot now: where, how big, how opaque, how hot.)
        let ks: Vec<((f64, f64), f64, f32, f32, u64, (f64, f64), f64, f32)> = p
            .knots
            .iter()
            .map(|k| {
                let age = now - k.born;
                let rr = k.r0 * (1.0 + age / 4.0).powf(0.45) + p.grow * k.travel;
                let a = knot_a(k, age, p.shade_steps) * (1.0 - k.handed);
                let hot = k.heat * (-(age as f32 / p.knot_cool)).exp();
                // (Stretched along its way, the faster the more: a knot
                // shooting up is a streak, not a ball.)
                let sp = k.vel.0.hypot(k.vel.1);
                let dir = if sp > 1e-3 { (k.vel.0 / sp, k.vel.1 / sp) } else { up };
                let stretch = 1.0 + p.stretch * (sp / 12.0).min(1.8);
                (k.p, rr, a, hot, k.seed, dir, stretch, k.tint)
            })
            .collect();
        let mut kd = vec![0.0f32; bw * bh];
        let mut kh = vec![0.0f32; bw * bh];
        // (Each knot's mottle, in its own frame, carried with it: the
        // smoke's texture, not coordinates stretched into grain.)
        let mut kt = vec![0.0f32; bw * bh];
        // (Their tint, weighted.)
        let mut ktn = vec![0.0f32; bw * bh];
        // (The knot each block is deepest inside, and how high up that knot
        // it is (-1 its bottom, 1 its top): each billow its own ball, lit on
        // top and shadowed under, so a cap reads as cauliflower, not one
        // smooth dome: cinematic and art critics, round five.)
        let mut kb = vec![[f32::NEG_INFINITY, 0.0f32]; bw * bh];
        let bumps = p.shade_steps;
        let drift = now * 0.2;
        kd.par_chunks_mut(bw).zip(kh.par_chunks_mut(bw)).zip(kt.par_chunks_mut(bw)).zip(ktn.par_chunks_mut(bw)).zip(kb.par_chunks_mut(bw)).enumerate().for_each(|(jj, ((((drow, hrow), trow), nrow), brow))| {
            let y = ((j0 + jj as i64) as f64 + 0.5) * m;
            for &(c, rr, a, hot, seed, dir, stretch, tint) in &ks {
                let e = 1.4 * rr * stretch;
                if (y - c.1).abs() > e || a <= 0.0 {
                    continue;
                }
                let sc = 1.0 / (rr * 0.3).max(1.0);
                let (ia, ib) = ((((c.0 - e) / m).floor() as i64 - i0).max(0), (((c.0 + e) / m).ceil() as i64 - i0).min(bw as i64 - 1));
                for ii in ia..=ib {
                    // (Already well past solid under the knots before it:
                    // deep in a cloud dozens overlap; perf, 10 Dec.)
                    if drow[ii as usize] > KNOT_FULL {
                        continue;
                    }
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
                    let n = vfast(seed, u, w);
                    let n3 = vfast(seed ^ 0x51DF, u * 5.3, w * 5.3 + 3.0);
                    // (The finer turns only near the edge, where they show:
                    // deep inside it is solid whatever they are; perf.)
                    let base = 1.0 + 0.55 * (n - 0.5) + 0.25 * (n3 - 0.5);
                    let edge = if d < base - 0.7 {
                        base
                    } else {
                        let n2 = vfast(seed ^ 0x51DE, u * 2.3 + 7.0, w * 2.3);
                        let n4 = vfast(seed ^ 0x51E0, u * 11.0 - 2.0, w * 11.0);
                        base + 0.35 * (n2 - 0.5) + 0.15 * (n4 - 0.5)
                    };
                    let k = (((edge - d) * 2.2).clamp(0.0, 1.0)) as f32 * a;
                    if bumps && k > 0.05 && ((edge - d) as f32) > brow[ii as usize][0] {
                        brow[ii as usize] = [(edge - d) as f32, (hh / (rr * edge.max(0.5))).clamp(-1.0, 1.0) as f32];
                    }
                    drow[ii as usize] += k;
                    trow[ii as usize] += k * (0.6 * n + 0.4 * n3) as f32;
                    nrow[ii as usize] += k * tint;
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
        let ds_now = p.dispersing(now);
        let cell = |i: i64, j: i64| -> Option<[f32; 4]> {
            let (x, y) = ((i as f64 + 0.5) * m, (j as f64 + 0.5) * m);
            let o = (j - j0) as usize * bw + (i - i0) as usize;
            let (fx, fy) = (((x - p.g.x0) / h) as f32, ((y - p.g.y0) / h) as f32);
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
            // (Its grain in its own carried frame, riding with it: keyed to
            // the world's cells, a cloud carried up slid behind a still
            // grain; art critic, 10 Dec.)
            // (Breaking up, in the coordinates its gas has carried since:
            // keyed to its frame alone, the grain slid under smoke the air's
            // eddies moved (art critic, break-up round).)
            let gc = p.grain.as_ref().map(|(gx, gy)| (p.sample(gx, fx, fy, (x - p.carried.0) as f32) as f64, p.sample(gy, fx, fy, (y - p.carried.1) as f32) as f64));
            let (gi, gj) = match gc {
                Some((ax, ay)) => ((ax / m).floor() as i64, (ay / m).floor() as i64),
                None => (i - (p.carried.0 / m).round() as i64, j - (p.carried.1 / m).round() as i64),
            };
            let gb = (dft_sim::noise::unit(dft_sim::noise::hash(p.seed, gi, gj, 0xED6E)) - 0.5) as f32;
            let ph = lump as f64 * 9.0;
            // (Fine churn in the gas's own carried coordinates: phased by
            // its lumpiness it drew a diagonal grating.)
            let _ = ph;
            // (Fine churn from the knots' carried mottle, or the gas's.)
            // (A blast's cloud billows by a texture fixed in its gas, in the
            // coordinates the gas has carried since it came in, so its lumps
            // roll, stretch and tear with the fluid's own flow: finer than
            // its grid can hold, and nothing drawn over it (Benjamin, 10 Dec:
            // "looks like there's sprites drawn over the fluid sim"). Its
            // lumps' tops lit, their undersides shadowed.)
            let bil = match gc.filter(|_| p.billow > 0.0) {
                Some((ax, ay)) => {
                    let l = p.billow / 2.5;
                    let b = |ax: f64, ay: f64| 0.5 * value(p.seed ^ 0xB111, ax / l, ay / l) + 0.3 * value(p.seed ^ 0xB112, 2.2 * ax / l, 2.2 * ay / l) + 0.2 * value(p.seed ^ 0xB113, 4.7 * ax / l, 4.7 * ay / l);
                    let b0 = b(ax, ay);
                    let d = 0.06 * l;
                    let bu = b(ax + d * p.up.0 as f64, ay + d * p.up.1 as f64);
                    Some((b0 as f32, ((b0 - bu) / 0.12).clamp(-1.0, 1.0) as f32))
                }
                None => None,
            };
            let fine = if kd[o] > 0.05 { (kt[o] / kd[o]).clamp(0.0, 1.0) } else { bil.map_or(lump, |b| b.0) };
            let gas_e = match bil {
                Some((b, _)) => gas * (0.35 + 1.3 * b * b + 0.3 * (lump - 0.5)),
                None => gas * (0.45 + 0.7 * lump + 0.4 * (fine - 0.5)),
            };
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
            let (bx, by) = ((x - p.g.x0) / h, (y - p.g.y0) / h);
            let edge_cells = bx.min(by).min(p.g.nx as f64 - bx).min(p.g.ny as f64 - by);
            let ef = ((edge_cells / (0.15 * p.g.nx.min(p.g.ny) as f64)) + 0.3 * (fine as f64 - 0.5)).clamp(0.0, 1.0) as f32;
            let sp = p.space.map_or(1.0, |(a, b)| (1.0 - ((x.hypot(y) - a) / (b - a).max(1.0)).clamp(0.0, 1.0)) as f32);
            // (A blast's cloud fades by its opacity and by holes from its
            // thin parts in, below; multiplied into a density that stood
            // past opaque in its cores, it held, then went in seconds: all
            // three critics, round four.)
            let dn = (kn + gas_e * clear) * ef * if p.shade_steps { 1.0 } else { p.fade } * sp;
            // (Ground near its smoke marked for its picture on the graphics
            // card, which moves blocks along the wind between steps: none
            // moved onto it. Painted into runs, dropped.)
            if gpu && dn + 0.05 * gb >= 0.3 * EDGE && under(x, y) {
                return Some(crate::fluidpic::GROUND);
            }
            if dn + 0.05 * gb < EDGE || under(x, y) {
                return None;
            }
            // (Fading, a blast's cloud breaks up into holes across its whole
            // body, riding with it, rather than thinning evenly and leaving
            // its densest cores standing: art critic's challenge, round
            // three.)
            // (And breaking up into the air (`disperse`), more and more of
            // it: the holes torn by its carried texture, which the air's
            // eddies stretch into streaks.)
            // (By its texture alone: by its thickness as well, as it thinned
            // out the holes took the lot at once.)
            let brk = if p.shade_steps { 1.0 - p.fade } else { 0.0 };
            if brk > 0.0 && (dn / (dn + 0.6)) * (0.45 + 0.8 * (0.6 * fine + 0.4 * lump) as f32) + 0.12 * gb < brk * 0.95 {
                return None;
            }
            // (Torn by a texture several blocks across, carried with its gas
            // and stretched by the air's eddies, with nothing block by block
            // in the test: hard ragged edges to its holes, growing until it is
            // rags, each going as the holes close over it; its thin parts
            // torn first. A veil thinned by dither read as speckle, the same
            // even haze (art and cinematic critics, break-up round).)
            // (And a rag thinner than a couple of cells goes (`tear`, each
            // cell its neighbours' lowest): stretched by the eddies, its last
            // rags were hairlines a block wide.)
            if ds_now > 0.0 && !p.tear.is_empty() {
                let cut = TEAR_END * ds_now.powf(1.6) - 0.25 * (dn.min(1.0) - 0.5);
                if p.sample(&p.tear, fx, fy, 1.0) < cut {
                    return None;
                }
            }
            // How hot (knots fresh from the mouth only), down FIRE's whole
            // ladder (white, yellow, orange, red, its smoke) into the dust,
            // block by block (art critic, round eight: white rings that
            // popped).
            let hot = (kh[o] / kn.max(0.3)) as f64;
            let g = patch(p.seed, gi, gj);
            let q = (1.0 - hot.min(1.0)) + 0.18 * g;
            // (Its shade from the lumpiness it carries and the block's own
            // roll, not from how thick it is: graded by thickness, each knot
            // was stepped rings, a soft disc: art critic, round nine.)
            // (Its mottle from where its gas came in, carried with it.)

            // (Its mottle: the knots' own, carried with them, or the gas's
            // carried lumpiness.)
            let tex = if kd[o] > 0.05 { (kt[o] / kd[o]).clamp(0.0, 1.0) as f64 } else { bil.map_or(lump, |b| b.0) as f64 };
            // (Soot or rock dust, by what is here, dithered where they mix:
            // one plume, two tracers.)
            let tn = if kd[o] > 0.05 { (ktn[o] / kd[o]).clamp(0.0, 1.0) } else { p.sample(&p.tint, fx, fy, 0.0) };
            let pal = if tn + 0.5 * gb > 0.5 { &DUST } else { p.pal };
            let over: f32 = p.sample(&over_cell, fx, fy, 0.0);
            let shade = ((0.22 - 0.5 * over as f64 + 0.12 * (tex - 0.5)) / 0.07 + gb as f64).round() * 0.07;
            // (A blast's cloud shaded by its palette's own steps, lit tops a
            // step or two lighter, never past its ends: multiplied, its soot
            // ran four or five steps past SOOT's darkest; art critic, round
            // three. The ion's keeps its multiplied shade.)
            // (At most a step lighter, two darker, so its texture still
            // moves it: clamped past SOOT's end, a big cloud was one flat
            // colour; art critic, round four.)
            let shade_q = if p.shade_steps {
                let lt = p.sample(&sky, fx, fy, 1.0) as f64;
                let bump = if kd[o] > 0.05 { kb[o][1] as f64 } else { bil.map_or(0.0, |b| 0.5 * b.1 as f64) };
                // (Over SOOT's whole ladder: its six steps span only some
                // 28 levels, so a step either way didn't show.)
                (2.0 - 3.0 * lt - 2.5 * bump + 0.6 * gb as f64).round().clamp(-2.0, 3.0) / p.pal.0.len() as f64
            } else {
                0.0
            };
            let qq = p.tone + (tex - 0.5) * 0.7 + (lump as f64 - 0.5) * 0.25 + g * 0.05 + shade_q;
            let c = if q < 0.85 {
                FIRE.at(0.12 + 0.75 * q)
            } else if p.shade_steps && p.pal.0[0] == crate::look::SOOT.0[0] {
                // (Two ways: its dust picks the palette, dithered where they
                // mix, and its light the step, counted from that palette's
                // lit end, so shade always darkens and dust always reads as
                // dust: on one joined ladder, rising dust lifted the shadowed
                // underside lighter than the core; the art critic's
                // challenge, round five. Dust from two steps down DUST's
                // ladder, near soot's light end, so a mix doesn't jump.)
                if tn as f64 + 0.6 * gb as f64 > 0.5 {
                    let n = DUST.0.len() as f64;
                    DUST.at(qq * (n - 2.0) / n + 2.0 / n)
                } else {
                    crate::look::SOOT.at(qq)
                }
            } else {
                pal.at(qq)
            };
            // (The smoke over it, out to some 80 m: the sky's light gets in
            // from above, so deep inside and underneath is darker, its tops
            // lighter: volume, not an even mottle (art critic, round ten).)
            // (Out to 250 m over it, each sample capped, so it doesn't
            // saturate a few tens of metres in: art critic, round eleven;
            // with the local slope too, so the moving field still shows.)
            // (Read from the plume's own whole grid, not the blocks drawn on
            // screen: clipped to the view, its top lightened in bands
            // toward the screen's edge: art critic, round thirteen.)
            // (Its steps dithered block by block, so no contour arcs.)
            let fz = if p.shade_steps { 1.0 } else { (1.0 + shade * (0.4 + 0.6 * q.min(1.0))) as f32 };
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
            // (Its fade folded into each block's opacity before the dither,
            // so it thins block by block: capped in quarter steps, the whole
            // cloud dropped a quarter in one frame; art and cinematic
            // critics, round five.)
            let a: f32 = if p.shade_steps { a * p.fade.max(0.0) } else { a };
            Some([c[0], c[1], c[2], alpha_dither(a, gb as f64)])
        };
        if gpu {
            // (Its wind at this step, its frame's motion with it, for the
            // card to move its blocks along until the next.)
            let wind = crate::fluidpic::Wind { x0: p.g.x0, y0: p.g.y0, h: p.g.h, nx: p.g.nx, ny: p.g.ny, uv: p.u.iter().zip(&p.v).map(|(&u, &v)| [u + p.carry.0, v + p.carry.1]).collect() };
            let pic = crate::sim::on_draw_pool(|| crate::fluidpic::paint(i0, i1, j0, j1 - 1, m, p.t, Some(wind), &cell));
            prof(4, tp);
            pm.pic = Some(std::sync::Arc::new(pic));
            pm.runs = Vec::new();
            pm.runs_ver += 1;
            return Painted::New;
        }
        let runs = crate::look::paint_runs(j0, j1, |_| [(i0, i1), (0, -1)], cell);
        prof(4, tp);
        pm.runs = runs;
        pm.runs_ver += 1;
    }
    Painted::New
}

fn draw_on(v: &View, grid: f64, now: f64, under: &(dyn Fn(f64, f64) -> bool + Sync), shafts: &[Shaft], flashes: &[Flash], ids: &[u64]) {
    let mut ps = PLUMES.lock().unwrap_or_else(|e| e.into_inner());
    reclaim(&mut ps);
    let (l, b, r, t) = v.bounds();
    *VIEW.lock().unwrap_or_else(|e| e.into_inner()) = Some((l, b, r, t));
    {
        let mut c = PAINT_CTX.lock().unwrap_or_else(|e| e.into_inner());
        c.retain(|k, _| ps.contains_key(k) || OUT.lock().unwrap_or_else(|e| e.into_inner()).contains_key(k));
        for &id in ids {
            c.insert(id, PaintCtx { v: *v, grid, shafts: shafts.to_vec(), flashes: flashes.to_vec() });
        }
    }
    // (Those out being stepped: their last picture, carried on as it rises.)
    {
        let mut out = OUT.lock().unwrap_or_else(|e| e.into_inner());
        for (id, g) in out.iter_mut() {
            if !ids.contains(id) || g.m <= 0.0 {
                continue;
            }
            if let Some(pic) = &g.pic {
                crate::fluidpic::show(*id ^ PIC_ID, pic, now);
                continue;
            }
            if g.runs.is_empty() {
                continue;
            }
            let g0 = g.m;
            let sh = ((g.carry.0 as f64 * (now - g.t).max(0.0) / g0).round() as i64, (g.carry.1 as f64 * (now - g.t).max(0.0) / g0).round() as i64);
            crate::look::put_runs_cached(v, g0, &g.runs, g.runs_ver, sh, &mut g.recs);
        }
    }
    let light = crate::fx::LIGHT.lock().unwrap().clone();
    for (id, p) in ps.iter_mut() {
        if !ids.contains(id) {
            continue;
        }
        if paint_plume(p, v, grid, now, under, shafts, flashes, &light) == Painted::Skip {
            continue;
        }
        let tq = std::time::Instant::now();
        if let Some(pic) = &p.pic {
            if crate::tune::screen("fluid_gpu", 1.0) > 0.5 {
                crate::fluidpic::show(*id ^ PIC_ID, pic, now);
                prof(5, tq);
                continue;
            }
        }
        let m = p.runs_key.1;
        let pm = &mut *p;
        let sh = ((pm.carry.0 as f64 * (now - pm.t).max(0.0) / m).round() as i64, (pm.carry.1 as f64 * (now - pm.t).max(0.0) / m).round() as i64);
        crate::look::put_runs_cached(v, m, &pm.runs, pm.runs_ver, sh, &mut pm.recs);
        prof(5, tq);
    }
    if std::env::var("DFT_PLUMEPROF").is_ok() && { static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0); N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 60 == 59 } {
        let v: Vec<f64> = PROF.iter().map(|a| a.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e6).collect();
        let dv: Vec<f64> = DPROF.iter().map(|a| a.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e6).collect();
        eprintln!("drawprof air {:.1} runs {:.1} drones {:.1} ms (per 60 frames)", dv[0], dv[1], dv[2]);
        eprintln!("plumeprof walls {:.1} step {:.1} light {:.1} knots {:.1} paint {:.1} put {:.1} ms (per 60 frames)", v[0], v[1], v[2], v[3], v[4], v[5]);
    }
}
