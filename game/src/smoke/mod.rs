//! The smoke module (Benjamin, 11 Dec 2026: "I'd like it to be fully
//! simulated and interact with everything that can act upon it ... Maybe it
//! should be a dedicated code module"; docs/design/smoke-module.md, with
//! the design-stage critics' reviews in docs/critiques/
//! 2026-12-11-smoke-module-design/).
//!
//! One simulated air for smoke, dust and steam, stepped on the graphics
//! card (shaders/smoke.wgsl) at a fixed 1/60 game second and drawn from its
//! fields (shaders/smoke_draw.wgsl). Visual only: not in the simulation or
//! its replays.
//!
//! Anything that makes smoke or pushes air calls this module's interface
//! (`source` now; pulses, movers and heat in the next stages), in world
//! coordinates, so it acts on all smoke and all smoke on all smoke.
//!
//! The air is held on one grid anchored in the world, never on the camera
//! (Benjamin, 12 Dec: "the clouds from multiple explosions should probably
//! combine and act as one fluid system"). Its cell size is picked from a
//! ladder (`LADDER`) so it holds the room every live blast asked for
//! (`Claim`); when a blast needs more room, or room elsewhere, a bigger grid
//! is made and the old one's air copied into it on the graphics card
//! (shaders/smoke_remap.wgsl), so every cloud stays one air with every
//! other. (Grids per blast, each its own air, cut a cloud where it crossed a
//! grid's edge, left a coarse grid's dust standing downrange, and two
//! blasts' clouds never met.)
//!
//! Smoke lives `smoke_life_s` of quiet (Benjamin, 12 Dec: 60 s was "kind of
//! arbitrary because leftover smoke hung in the air far too long. perhaps
//! it should begin fading when it's been relatively inactive for a while,
//! dynamically"): each cell carries its smoke's age (mass-weighted, so
//! smoke mixed keeps the mean age), whose clock, one for the grid, runs
//! fully once its air has calmed (its smoke's mean speed under
//! `smoke_quiet` of the most it has been lately) and at `smoke_busy_rate`
//! while it is stirred or a blast feeds it; drawn fully until the
//! last `smoke_fade_s`, then faded evenly over the whole cloud on a
//! decaying curve, and taken out at the end.
use crate::view::View;
use bevy::asset::{uuid_handle, RenderAssetUsages};
use bevy::mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::{Shader, ShaderRef};
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin, MeshMaterial2d};
use std::sync::{Arc, Mutex};

mod gpu;
mod pour;
pub use pour::*;

pub const STEP_SHADER: Handle<Shader> = uuid_handle!("6b1d0f3e-92a4-4c57-8e1b-3fa0c2d97e14");
pub const DRAW_SHADER: Handle<Shader> = uuid_handle!("0c8e7a52-1f6b-4d39-a2e4-7b95d1c06f28");
pub const REMAP_SHADER: Handle<Shader> = uuid_handle!("3f6a1c88-5d2e-4b07-9e43-c1a8d07b5e92");

/// Cells across a grid.
pub const N: u32 = 512;
/// The cell sizes a grid can have (m): steps of two, so the one grid is
/// never more than twice as coarse as the room asked for needs.
pub const LADDER: [f64; 11] = [0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0, 256.0, 512.0];
/// The finest rung for anything but the cutters' wisps (2 m): blasts', fires'
/// and vents' air as before the wisps came (15 Dec).
const RUNG_COARSE_MOST: usize = 2;
/// The cell size movers' drag rates are worked out for (m).
const MOVER_H: f64 = 4.0;
/// The step (game s).
pub const STEP_S: f64 = 1.0 / 60.0;
/// Steps a frame at most; past them the step lengthens up to this many
/// times STEP_S, then the smoke runs late (and that is logged).
pub const STEPS_MOST: usize = 3;
pub const STEP_LONGEST: f64 = 10.0 * STEP_S / 3.0;
/// Drawn at this depth: behind the ground's tiles (at -20 to 3, their air
/// clear) and everything else, in front of the sky (-500). So the ground
/// hides it at its own blocks, every frame, and drones and rock in the air
/// show in it (the build critics, 11 Dec: drawn over everything at 15, it
/// covered rock in the solver's cells and hid what flew through it).
const Z: f32 = -200.0;
/// ...and again here, in front of the ground's tiles (-20 to 3) and behind
/// everything that flies (fog 8, sparks and drones 13 to 15), wherever it is
/// two cells clear of the ground (the drawing's choice, each half drawing
/// only its own blocks). The tiles paint the atmosphere's haze over the air
/// at up to most of full strength: behind them every cloud was washed to
/// the haze's lavender and looked half see-through, while drones, rock and
/// sparks in the same air were drawn clear (Benjamin, 12 Dec: "the smoke
/// looks a bit too transparent in all cases").
const Z_FRONT: f32 = 4.0;
/// Over the drones' blocks (z 14 and 15): only burning gas is drawn there.
const Z_OVER: f32 = 16.0;
/// Field slots in a grid's buffer (shaders/smoke.wgsl), and the multigrid's
/// levels after them.
pub const SLOTS: u32 = 52;
/// The ground within each cell, 16 x 16 sub-blocks, a bit each (slots 39 to
/// 46, two rows a slot, as the float's bits; at 8 x 8 a big blast's 64 m
/// cells left lavender notches 8 m wide along the ground): for the drawing, so smoke is
/// drawn in front right down to the ground, not behind the ground's tiles
/// and their haze for a cell or two (Benjamin, 12 Dec: a lavender band of
/// speckle along the ground, 100 m deep under a 3 Mt cloud's 64 m cells).
pub const SLOT_FINE: u32 = 39;
pub const SLOT_SOLID: u32 = 22;
/// The multigrid's coarsest level (cells across).
pub const MG_COARSEST: u32 = 8;

/// Smoke and heat put in, in world coordinates: within about `r` m of
/// `at`, concentrations added (kg/m³: dust, soot, steam), heat raising the
/// air to at most `heat` K over it, and the air taking `take` of `vel`
/// (m/s). `size` (m): how big what it makes will grow, the room it asks the
/// grid for (0: none; put in only if the grid already reaches it).
#[derive(Clone, Copy, Debug)]
pub struct Source {
    pub at: (f64, f64),
    pub r: f64,
    pub dust: f32,
    pub soot: f32,
    pub steam: f32,
    pub heat: f32,
    pub vel: (f32, f32),
    pub take: f32,
    pub size: f64,
    /// Its age when put in, on smoke's clock (s; 0 for new smoke): a
    /// cutter's wisp comes in near the end of smoke's life, so it fades in
    /// seconds instead of piling up for a minute.
    pub age0: f32,
    /// Fuel put in (kg/m³): burns where the gas is hot enough (over about
    /// 500 K) and has air, at `burn` (1/s, its own turnover: about its speed
    /// over its size), giving heat (up to a flame's 2,250 K) and some soot
    /// (docs/design/fluid-fire.md).
    pub fuel: f32,
    pub burn: f32,
}

static QUEUE: Mutex<Vec<Source>> = Mutex::new(Vec::new());

/// Fires burning in sight (sim.rs HeatGrid::fires): each patch's middle (m)
/// and how many cells burn; renewed four times a second, poured every
/// frame.
static FIRES: Mutex<Vec<(f64, f64, f32)>> = Mutex::new(Vec::new());

/// Each burning patch's light (its 8 m square), eased: strength and when last seen (game s).
static FIRE_LIGHTS: Mutex<std::collections::BTreeMap<(i64, i64), (f32, f64)>> = Mutex::new(std::collections::BTreeMap::new());

pub fn set_fires(f: &[(f64, f64, f32)]) {
    let mut v = FIRES.lock().unwrap_or_else(|e| e.into_inner());
    v.clear();
    v.extend_from_slice(f);
}

/// A fire's source is marked by this `take` (it drags no air): its smoke
/// comes in young, never at the age of a blast whose room it burns in (it
/// was, and once that blast was older than smoke's life, a fire's smoke
/// was taken out as it came: 12 Dec, filmed).
const FIRE_TAKE: f32 = -1.0;

/// Room for the cutters' wisps round (x, y), `w` m either side, asked for
/// at game time `t` and kept `keep` s: a grid holding only such room may
/// be as fine as half a metre a cell.
pub fn claim_wisps(x: f64, y: f64, w: f64, t: f64, keep: f64) {
    let mut q = CLAIMS_IN.lock().unwrap_or_else(|e| e.into_inner());
    if q.len() < CLAIMS_MOST {
        q.push(Claim { lo: (x - w, y - w), hi: (x + w, y + w), t, born: None, feed_s: 0.0, keep: Some(keep), fine: true });
    }
}

/// Puts smoke, heat or a push into the air this frame.
pub fn source(s: Source) {
    QUEUE.lock().unwrap_or_else(|e| e.into_inner()).push(s);
}

/// A body moving through the air this frame: where, how big (m), how fast
/// (m/s), and how quickly it drags the air it sweeps to its own speed
/// (1/s: its drag ½ρC_dAv² over the air in its cell, worked out by the
/// caller, times the lever's `mover_wake`).
#[derive(Clone, Copy, Debug)]
pub struct Mover {
    pub at: (f64, f64),
    pub r: f64,
    pub vel: (f32, f32),
    pub rate: f32,
}

static MOVERS: Mutex<Vec<Mover>> = Mutex::new(Vec::new());

pub fn mover(m: Mover) {
    let mut q = MOVERS.lock().unwrap_or_else(|e| e.into_inner());
    if q.len() < MOVERS_MOST {
        q.push(m);
    }
}

/// Bodies moving through the air, at most, a frame; and after merging by
/// place, at most, a grid; and sources a grid a frame.
pub const MOVERS_MOST: usize = 4000;
pub const BODIES_MOST: usize = 128;
pub const SOURCES_MOST: usize = 128;

/// A blast's air front (stage 2): from `at` at game time `t0`, a charge of
/// `tnt_kg` kilograms of TNT's blast (a nuclear charge's half its yield;
/// a surface burst's doubled by the ground, 1.8). Its front's radius and
/// the air's speed behind it come from Kinney & Graham's (1985) fits for
/// overpressure and positive-phase duration, scaled by W^(1/3), and the
/// Rankine-Hugoniot relations; the air behind it moves out then back by
/// Friedlander's form (shaders/smoke.wgsl `pulse_wind`).
#[derive(Clone, Debug)]
pub struct Pulse {
    pub at: (f64, f64),
    pub t0: f64,
    pub tnt_kg: f64,
    /// The front's radius at each 10 ms after t0 (m).
    radius: Vec<f64>,
}

static PULSES: Mutex<Vec<Pulse>> = Mutex::new(Vec::new());
/// Blast fronts running at once, at most.
const FRONTS_MOST: usize = 16;

/// Room asked of the grid: a box in world coordinates (m, from the body's
/// middle), and when it was last asked for (game s). Kept for smoke's life
/// after that; the grid holds every live claim.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Claim {
    pub(crate) lo: (f64, f64),
    pub(crate) hi: (f64, f64),
    pub(crate) t: f64,
    /// A blast's room: when it went off. Smoke put in inside it counts its
    /// age from then (rock it threw trails dust for a minute; aged from when
    /// it was put in, that dust kept the blast's cloud young past its life).
    pub(crate) born: Option<f64>,
    /// A blast's: how long it counts as feeding its cloud (s; its cloud
    /// still rising), keeping smoke's clock slow: `smoke_fed_s` at 1 kt,
    /// as the yield's fourth root (a cloud's rise time scales about so).
    pub(crate) feed_s: f64,
    /// How long it is kept after it was last asked for (s; None: as long
    /// as smoke can live). The cutters' wisps: a few seconds.
    pub(crate) keep: Option<f64>,
    /// Only wisps' room: a grid holding only such room may be finer than
    /// 2 m a cell (`LADDER`'s first rungs).
    pub(crate) fine: bool,
}

pub(crate) static CLAIMS_IN: Mutex<Vec<Claim>> = Mutex::new(Vec::new());
const CLAIMS_MOST: usize = 256;

/// How long smoke lives on its clock (s of quiet air; see the module's
/// notes), and how much of that is its fade.
pub fn life_s() -> f64 {
    if vacuum() {
        return crate::tune::screen("smoke_vacuum_life_s", 8.0).clamp(1.0, 600.0);
    }
    crate::tune::screen("smoke_life_s", 40.0).clamp(1.0, 600.0)
}

/// Whether the body has no air (set each frame by `step`). With none
/// there is nothing to hold smoke up, carry it or keep it warm: a blast's
/// dust and gas fly out, thin and are gone in seconds, with no buoyant
/// rise, no slow clock while it moves, and its glow radiated away at once.
/// (Until 14 Dec the air's rules ran on airless bodies too: on the 2 km
/// asteroid, with next to no pull, nothing rose, mixed or cooled, so a
/// 50 kt charge's cloud sat glowing orange for up to 200 s; Benjamin:
/// "a bowl of yellowish smoke ... I don't think it should even be there",
/// "the smoke stays for a lot longer than it should".)
static VACUUM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn vacuum() -> bool {
    VACUUM.load(std::sync::atomic::Ordering::Relaxed)
}

/// How fast smoke's clock runs while its air is busy (1 while quiet).
pub fn busy_rate() -> f64 {
    if vacuum() {
        return 1.0;
    }
    crate::tune::screen("smoke_busy_rate", 0.2).clamp(0.02, 1.0)
}

/// The longest smoke can live (game s): its life all spent busy.
pub fn life_most_s() -> f64 {
    life_s() / busy_rate()
}

pub fn fade_s() -> f64 {
    if vacuum() {
        return crate::tune::screen("smoke_vacuum_fade_s", 5.0).clamp(0.5, life_s());
    }
    crate::tune::screen("smoke_fade_s", 10.0).clamp(0.5, life_s())
}

/// The box round the points given.
fn hull(pts: &[(f64, f64)]) -> ((f64, f64), (f64, f64)) {
    let mut lo = (f64::MAX, f64::MAX);
    let mut hi = (f64::MIN, f64::MIN);
    for p in pts {
        lo = (lo.0.min(p.0), lo.1.min(p.1));
        hi = (hi.0.max(p.0), hi.1.max(p.1));
    }
    (lo, hi)
}

type Room = ((f64, f64), (f64, f64));

/// The rung for a grid holding room `w` m across: the finest whose grid is
/// a fifth wider, with two cells to spare either side.
fn rung_for(w: f64, fine: bool) -> usize {
    let r = LADDER.iter().position(|&h| N as f64 * h >= 1.2 * w + 4.0 * h).unwrap_or(LADDER.len() - 1);
    if fine { r.max(FINE_FLOOR.load(std::sync::atomic::Ordering::Relaxed) as usize) } else { r.max(RUNG_COARSE_MOST) }
}

/// The finest rung a new fine grid gets: cells no finer than the screen's pixel (`smoke_cell_px`
/// pixels a cell), at most RUNG_COARSE_MOST (Benjamin, 18 Dec, on trading a little fidelity for
/// speed: "The smoke pressure and smoke grid sacrifices seem worth it. Remember, this isn't a
/// computer assessing realistic smoke, it's a player looking for a pretty design"). Half-metre
/// cells at a metre a pixel were four cells a pixel nobody sees; a grid already made keeps its
/// cells as the zoom changes, so zooming builds no grids.
static FINE_FLOOR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// How wide (m) the grid for room `w` m across is.
fn span_for(w: f64, fine: bool) -> f64 {
    N as f64 * LADDER[rung_for(w, fine)]
}

/// The live claims in clusters, each the box round them: claims whose
/// boxes, widened by an eighth of their size either side, touch; and
/// clusters whose grids (as wide as `span_for` makes them) would overlap.
fn cluster_rooms(claims: &[Claim]) -> Vec<(Room, bool)> {
    let touch = |a: &Room, b: &Room| a.0 .0 <= b.1 .0 && b.0 .0 <= a.1 .0 && a.0 .1 <= b.1 .1 && b.0 .1 <= a.1 .1;
    let reach = |b: &Room, fine: bool| {
        let w = 0.5 * span_for((b.1 .0 - b.0 .0).max(b.1 .1 - b.0 .1), fine);
        let m = (0.5 * (b.0 .0 + b.1 .0), 0.5 * (b.0 .1 + b.1 .1));
        ((m.0 - w, m.1 - w), (m.0 + w, m.1 + w))
    };
    let mut boxes: Vec<Room> = claims
        .iter()
        .map(|c| {
            let k = 0.125 * (c.hi.0 - c.lo.0).max(c.hi.1 - c.lo.1);
            ((c.lo.0 - k, c.lo.1 - k), (c.hi.0 + k, c.hi.1 + k))
        })
        .collect();
    let mut fine: Vec<bool> = claims.iter().map(|c| c.fine).collect();
    loop {
        let mut pair = None;
        for i in 0..boxes.len() {
            for j in i + 1..boxes.len() {
                if touch(&boxes[i], &boxes[j]) || touch(&reach(&boxes[i], fine[i]), &reach(&boxes[j], fine[j])) {
                    pair = Some((i, j));
                    break;
                }
            }
            if pair.is_some() {
                break;
            }
        }
        let Some((i, j)) = pair else { break };
        let b = boxes.swap_remove(j);
        let fb = fine.swap_remove(j);
        fine[i] &= fb;
        let a = &mut boxes[i];
        *a = ((a.0 .0.min(b.0 .0), a.0 .1.min(b.0 .1)), (a.1 .0.max(b.1 .0), a.1 .1.max(b.1 .1)));
    }
    // (At most GRIDS_MOST: past it, the two whose box together is smallest
    // merge, onto a coarser grid; unbounded, every far pour got a 44 MB grid
    // stepped every frame: the performance critic, 12 Dec.)
    while boxes.len() > GRIDS_MOST {
        let mut best = (f64::MAX, 0, 1);
        for i in 0..boxes.len() {
            for j in i + 1..boxes.len() {
                let (a, b) = (boxes[i], boxes[j]);
                let w = (a.1 .0.max(b.1 .0) - a.0 .0.min(b.0 .0)).max(a.1 .1.max(b.1 .1) - a.0 .1.min(b.0 .1));
                if w < best.0 {
                    best = (w, i, j);
                }
            }
        }
        let b = boxes.swap_remove(best.2);
        let fb = fine.swap_remove(best.2);
        fine[best.1] &= fb;
        let a = &mut boxes[best.1];
        *a = ((a.0 .0.min(b.0 .0), a.0 .1.min(b.0 .1)), (a.1 .0.max(b.1 .0), a.1 .1.max(b.1 .1)));
    }
    boxes.into_iter().zip(fine).collect()
}

/// Grids at most.
const GRIDS_MOST: usize = 6;

/// How long the room a grid's smoke held stands after its last renewal (s).
const HOLD_KEEP_S: f64 = 2.0;

/// A claim added to the live ones: refreshes one that already holds it.
fn add_claim(claims: &mut Vec<Claim>, c: Claim) {
    if let Some(k) = claims.iter_mut().find(|k| c.born.is_none() && k.fine == c.fine && k.lo.0 <= c.lo.0 && k.lo.1 <= c.lo.1 && k.hi.0 >= c.hi.0 && k.hi.1 >= c.hi.1) {
        k.t = k.t.max(c.t);
        return;
    }
    if claims.len() >= CLAIMS_MOST {
        let k = &mut claims[0];
        k.lo = (k.lo.0.min(c.lo.0), k.lo.1.min(c.lo.1));
        k.hi = (k.hi.0.max(c.hi.0), k.hi.1.max(c.hi.1));
        k.t = k.t.max(c.t);
        k.fine &= c.fine;
        k.keep = match (k.keep, c.keep) { (Some(a), Some(b)) => Some(a.max(b)), _ => None };
        return;
    }
    claims.push(c);
}

/// What the log reports each second: grids, fronts, game time the smoke is
/// behind, steps last frame.
pub static STATS: Mutex<(usize, usize, f64, usize)> = Mutex::new((0, 0, 0.0, 0));

const P0: f64 = 101_325.0;
const C0: f64 = 340.0;
const GAMMA: f64 = 1.4;

/// Peak overpressure over the ambient (Pa) at `r` m from a charge of `w`
/// kg TNT (Kinney & Graham).
pub fn overpressure(r: f64, w: f64) -> f64 {
    let z = r / w.max(1e-6).cbrt();
    let a = 808.0 * (1.0 + (z / 4.5).powi(2));
    let b = (1.0 + (z / 0.048).powi(2)).sqrt() * (1.0 + (z / 0.32).powi(2)).sqrt() * (1.0 + (z / 1.35).powi(2)).sqrt();
    P0 * a / b
}

/// The positive phase's duration (s) there (Kinney & Graham).
pub fn positive_s(r: f64, w: f64) -> f64 {
    let wc = w.max(1e-6).cbrt();
    let z = r / wc;
    let ms = 980.0 * (1.0 + (z / 0.54).powi(10)) / ((1.0 + (z / 0.02).powi(3)) * (1.0 + (z / 0.74).powi(6)) * (1.0 + (z / 6.9).powi(2)).sqrt());
    ms * wc / 1000.0
}

/// The air's speed just behind a front of overpressure `dp` (Pa), and the
/// front's own speed (m/s) (Rankine-Hugoniot).
pub fn behind_front(dp: f64) -> (f64, f64) {
    let q = dp / P0;
    let u = C0 * q / GAMMA / (1.0 + (GAMMA + 1.0) / (2.0 * GAMMA) * q).sqrt();
    let front = C0 * (1.0 + (GAMMA + 1.0) / (2.0 * GAMMA) * q).sqrt();
    (u, front)
}

/// A blast's air front into the smoke.
/// How long a blast of `tnt_kg` counts as feeding its cloud (s): its cloud
/// rises for about that long (Benjamin, 12 Dec, a 3 Mt cloud "suddenly
/// disappearing": at 20 s for every yield, it went quiet by its peak's
/// measure and faded at a minute while still climbing).
fn feed_s(tnt_kg: f64) -> f64 {
    let s = crate::tune::screen("smoke_fed_s", 20.0);
    (s * (tnt_kg / 1e6).max(1e-6).powf(0.25)).clamp(s.min(10.0), 300.0)
}

pub fn pulse(at: (f64, f64), t0: f64, tnt_kg: f64) {
    // Its front's radius over time, every 10 ms, out to where it drops
    // under 7 kPa (barely a push on smoke; carried on to 0.2 m/s, every
    // front of a kiloton or more ran five minutes and crossed every grid:
    // the performance critic, 11 Dec).
    let mut radius = Vec::new();
    let mut r = 0.5 * tnt_kg.max(1.0).cbrt();
    for _ in 0..30_000 {
        radius.push(r);
        let dp = overpressure(r, tnt_kg);
        let (_, front) = behind_front(dp);
        if dp < 7_000.0 {
            break;
        }
        // (Ten 1 ms steps a stored one.)
        for _ in 0..10 {
            let (_, f) = behind_front(overpressure(r, tnt_kg));
            r += f * 0.001;
        }
        let _ = front;
    }
    // The room its smoke will need for its life: up to where its cloud
    // stands at a minute (Glasstone's Table 2.12, 1 Mt about 9.7 km at
    // 66 s, scaled as W^(1/4)), and out to either side as far as its front
    // lifts dust thickly (`smoke_room_kpa`, 20 kPa) or half its height.
    // (Its front lifts dust out to 7 kPa, but past the room only while the
    // grid already reaches there: the room at 7 kPa put a 1 Mt blast's cloud
    // on 128 m cells.)
    {
        let rr = at.0.hypot(at.1).max(1.0);
        let up = (at.0 / rr, at.1 / rr);
        let side = (-up.1, up.0);
        let top = (9700.0 * (tnt_kg / 0.9e9).max(1e-9).powf(0.25)).clamp(300.0, 40_000.0);
        let kpa = crate::tune::screen("smoke_room_kpa", 20.0) * 1000.0;
        let reach = radius.iter().copied().find(|&r| overpressure(r, tnt_kg) < kpa).unwrap_or(*radius.last().unwrap_or(&0.0));
        let w = reach.max(0.5 * top);
        let pts: Vec<(f64, f64)> = [(-w, -0.1 * top), (w, -0.1 * top), (-w, top), (w, top)].iter().map(|&(s, u)| (at.0 + side.0 * s + up.0 * u, at.1 + side.1 * s + up.1 * u)).collect();
        let (lo, hi) = hull(&pts);
        CLAIMS_IN.lock().unwrap_or_else(|e| e.into_inner()).push(Claim { lo, hi, t: t0, born: Some(t0), feed_s: feed_s(tnt_kg), keep: None, fine: false });
    }
    let mut ps = PULSES.lock().unwrap_or_else(|e| e.into_inner());
    if ps.len() >= FRONTS_MOST {
        ps.remove(0);
    }
    ps.push(Pulse { at, t0, tnt_kg, radius });
}

impl Pulse {
    /// Its front's radius (m) at game time `t`, or None once it is spent.
    fn front(&self, t: f64) -> Option<f64> {
        let k = (t - self.t0) / 0.01;
        if k < 0.0 {
            return None;
        }
        let i = k.floor() as usize;
        if i + 1 >= self.radius.len() {
            return None;
        }
        let f = k - i as f64;
        Some(self.radius[i] * (1.0 - f) + self.radius[i + 1] * f)
    }
}

/// What dust off the ground at a place is: its colour (0..1, sRGB) and how
/// much light a kilogram of it stops (m²/kg), or steam (water, ice).
enum GroundDust {
    /// Dust's colour, its light stopped a kilogram, and the share of it
    /// that is smoke from plants burning instead.
    Dust([f32; 3], f32, f32),
    Steam,
}

/// The ground straight down from `at` (to 96 m under it): what its dust is.
/// Airborne dust is paler than the rock it came from (fine grains scatter
/// more light), so its colour is taken a quarter toward pale grey; powder
/// (regolith, sand) is finer than rock crushed by a blast and stops more
/// light a kilogram.
fn ground_dust(at: (f64, f64), mirror: &crate::sim::Mirror, pl: &dft_sim::planet::Planet) -> GroundDust {
    let rr = at.0.hypot(at.1).max(1.0);
    let up = (at.0 / rr, at.1 / rr);
    let top = rr.max(pl.surface_radius(up.0, up.1) + 4.0);
    // (Plants are cells of their own, "flora ..." materials, standing on the
    // ground: counted as fuel, not taken for the ground. Taken for it, a
    // wooded hill's dust came out olive green: 12 Dec.)
    let mut m = dft_sim::materials::VACUUM;
    let mut d = 0.0;
    let mut plants = 0;
    while d < top - rr + 96.0 {
        let r = top - d;
        let (cx, cy) = ((up.0 * r).floor() as i64, (up.1 * r).floor() as i64);
        m = mirror.get(cx, cy).unwrap_or_else(|| pl.base_material(cx, cy));
        if m != dft_sim::materials::VACUUM {
            if pl.mats.get(m).name.starts_with("flora ") {
                plants += 1;
                m = dft_sim::materials::VACUUM;
            } else {
                break;
            }
        }
        d += 1.0;
    }
    // Burning plants' share: a tree's column (some 10-20 cells) gives about
    // a third of what goes up as soot (`smoke_plant_soot`).
    // (Fire smoke is 1-2% of the fuel burned, and a blast's fireball burns a
    // forest's thin parts only: about a hundredth of the cloud, at most a
    // twentieth; a third was 30 times too much: the accuracy critic, 12 Dec.)
    let burn = (plants as f32 * crate::tune::screen("smoke_plant_soot", 0.0015) as f32).min(0.05);
    if m == dft_sim::materials::VACUUM {
        return GroundDust::Dust([0.58, 0.55, 0.5], crate::tune::screen("smoke_dust_k", 800.0) as f32, burn);
    }
    let mat = pl.mats.get(m);
    let name = mat.name.as_str();
    // (Water, ice and steam by name: by substring, "pumice" and "lattice"
    // went up as steam, and methane or nitrogen ice would have too, which
    // boil off as clear gas: the accuracy critic, 12 Dec.)
    if matches!(name, "water" | "ice" | "steam") {
        return GroundDust::Steam;
    }
    // (Its colour as the ground is drawn on screen, the body's own palette
    // and the ground's shading with depth: its natural colour showed olive
    // and lava orange no palette has: the art critic, 12 Dec.)
    // (Molten ground gives dark rock's dust, never its glow: dust off a lava
    // pool came out fire orange, which the smoke never draws: 12 Dec.)
    let c = if matches!(mat.state, dft_sim::materials::State::Liquid) {
        [70, 62, 58]
    } else {
        dft_sim::render::colour_at(pl, m, ((up.0 * (top - d)).floor()) as i64, ((up.1 * (top - d)).floor()) as i64, pl.surface_radius(up.0, up.1))
    };
    // (Greyed halfway toward its own brightness and a fifth toward pale grey:
    // fine dust in the air is a muted, paler version of its ground; at the
    // ground's full colour the strata's gold and slate stood in the cloud as
    // hard camouflage patches: 12 Dec, filmed. `smoke_dust_grey`.)
    let col = [0, 1, 2].map(|i| c[i] as f32 / 255.0);
    let grey = crate::tune::screen("smoke_dust_grey", 0.5) as f32;
    let lum = 0.3 * col[0] + 0.59 * col[1] + 0.11 * col[2];
    let col = [0, 1, 2].map(|i| 0.8 * (col[i] + grey * (lum - col[i])) + 0.2 * 0.62);
    // (One figure for all ground: "powder stops more" had sand backwards,
    // coarser than a blast's fines: the accuracy critic, 12 Dec.)
    let k = crate::tune::screen("smoke_dust_k", 800.0) as f32;
    GroundDust::Dust(col, k, burn)
}

/// A grid: its rung, corner (m, from the body's middle, a whole number of
/// cells), the buffer holding its fields, how it is drawn.
struct Grid {
    rung: usize,
    corner: (f64, f64),
    buffer: Handle<ShaderBuffer>,
    material: Handle<SmokeMaterial>,
    entity: Entity,
    /// Drawn again in front of the ground's tiles where it is well clear of
    /// the ground (see `Z_FRONT`).
    front: Handle<SmokeMaterial>,
    front_entity: Entity,
    /// Its flames drawn again over the machines and drones (`Z_OVER`): fire
    /// engulfs what is in it (the build critics, 17 Dec: the Accumulator
    /// drawn whole over its own landing's fire).
    over: Handle<SmokeMaterial>,
    over_entity: Entity,
    /// The ground's cells as walls: being worked out, and sent.
    walls_job: Option<Arc<Mutex<Option<Vec<f32>>>>>,
    walls_t: f64,
    /// Seconds it has run (its grain's cycle).
    age: f64,
    /// Frames it has been stepped (its sky light's turn: each grid its own,
    /// counted once a frame; one counter for all grids, bumped per grid, lit
    /// a second grid never: the performance critic, 12 Dec).
    frames: u32,
    /// When something was last put into it (game s), and its first
    /// source's radius (its cloud's virtual origin).
    last_fed: f64,
    r0: f64,
    /// When a blast last fed it (game s; -inf never): its smoke's slow clock holds only so long
    /// after.
    blast_fed: f64,
    /// Game time owed it while out of sight and stepped less often (s).
    owed_off: f64,
    /// The box its step works in (level 0 cells: corner, size; size 0 the whole grid), since
    /// when a smaller one has been asked for (it shrinks a second later), and the box last sent
    /// (the air outside is stilled when it changes).
    step_box: [u32; 4],
    box_since: Option<f64>,
    sent_box: [u32; 4],
    /// Holding only the cutters' wisps: its smoke's clock never runs slow
    /// (the flying cutters always stir its air: on the slow clock a 12 s
    /// wisp lasted a minute and they piled up into a cloud; 15 Dec).
    fine: bool,
    /// The grids it took over from, their air copied in before its first
    /// step: each one's buffer, corner and cell size.
    remap_from: Vec<(Handle<ShaderBuffer>, (f64, f64), f64)>,
}

impl Grid {
    /// Whether it holds the box with two cells to spare.
    fn holds(&self, lo: (f64, f64), hi: (f64, f64)) -> bool {
        let span = N as f64 * self.h();
        let m = 2.0 * self.h();
        lo.0 >= self.corner.0 + m && lo.1 >= self.corner.1 + m && hi.0 <= self.corner.0 + span - m && hi.1 <= self.corner.1 + span - m
    }

    fn h(&self) -> f64 {
        LADDER[self.rung]
    }

    /// Who it is, for sending each source to one grid.
    fn corner_key(&self) -> (i64, i64) {
        ((self.corner.0 * 4.0) as i64 ^ ((self.rung as i64) << 40), (self.corner.1 * 4.0) as i64)
    }

    fn contains(&self, p: (f64, f64), margin: f64) -> bool {
        let span = N as f64 * self.h();
        p.0 > self.corner.0 + margin && p.1 > self.corner.1 + margin && p.0 < self.corner.0 + span - margin && p.1 < self.corner.1 + span - margin
    }
}

#[derive(Resource, Default)]
struct Smoke {
    grids: Vec<Grid>,
    quad: Handle<Mesh>,
    palettes: Handle<ShaderBuffer>,
    pal_index: [u32; 8],
    /// Game time not yet stepped (s), and the clock it was last read at.
    owed: f64,
    /// How far behind the game's clock it is (s), for the log.
    pub lag: f64,
    /// Sources waiting for a step.
    pending: Vec<Source>,
    /// The room live smoke has asked for.
    claims: Vec<Claim>,
    /// The room each grid's visible smoke holds (its buffer's id), from its last coarse copy:
    /// renewed with each, kept `HOLD_KEEP_S` past its grid's end so the grid taking over
    /// keeps it till its own copy is read.
    holds: Vec<(AssetId<ShaderBuffer>, Claim)>,
    /// Grids taken over, kept a few frames until their air is copied out:
    /// buffer, material, frames left.
    retiring: Vec<(Handle<ShaderBuffer>, Handle<SmokeMaterial>, u32)>,
    /// The ground colours dust has come off (as drawn), at most 8, the
    /// drawing's ramp of ground dust; and the DUST palette's mean brightness.
    tints: Vec<[f32; 3]>,
    dust_mean: f32,
}

/// What the drawing thread runs for one grid this frame.
pub(crate) struct GridFrame {
    pub buffer: AssetId<ShaderBuffer>,
    pub n: u32,
    pub h: f32,
    pub corner: (f32, f32),
    pub g: f32,
    pub steps: Vec<f32>,
    pub time: f32,
    pub sources: Vec<[f32; 20]>,
    pub walls: Option<Vec<f32>>,
    pub flags: u32,
    pub tune: [f32; 8],
    /// The ground's radius under the grid (m, from the middle).
    pub surf_r: f32,
    /// How many of `sources` act on every step (fronts and bodies, first),
    /// and how many of those are fronts (first of all).
    pub sources_lasting: usize,
    pub npulse: usize,
    /// Its first source's radius (m).
    pub r0: f32,
    /// The grids whose air is copied in first: buffer, corner, cell size.
    pub remap: Vec<(AssetId<ShaderBuffer>, (f32, f32), f32)>,
    /// Smoke's life (s); Friedlander's decay for blast fronts' wind; cells
    /// at the grid's edges over which smoke drains away.
    pub life: f32,
    pub front_b: f32,
    pub edge: f32,
    /// The share of dust put in that is fine (`smoke_fines`).
    pub fines: f32,
    /// Smoke's clock: the share of its peak stirring under which the grid's
    /// air is quiet and over which stirred, the clock's rate while stirred,
    /// and 1 while a blast feeds the grid.
    pub quiet: [f32; 4],
    /// Whether the sky's light through it is worked out again this frame
    /// (every `smoke_light_every` frames: it changes slowly, and marching 64
    /// cells up from every cell every frame was a large share of the cost).
    pub light: bool,
    /// The box the step works in (level 0 cells: corner, size; size 0 the whole grid), and
    /// whether the air outside it is stilled first (the box changed).
    pub region: [u32; 4],
    pub calm: bool,
    /// The body's wind at 100 m (m/s) and its eddies' speed (m/s); 0 with no air.
    pub wind: f32,
    pub stir: f32,
}

pub(crate) static FRAMES: Mutex<Vec<GridFrame>> = Mutex::new(Vec::new());
/// Grid frames that may wait for the drawing thread at most.
pub(crate) const FRAMES_MOST: usize = 24;

/// The coarse copy's cells across (each 8 x 8 of a grid's).
pub const MAP_N: u32 = 64;

/// Each grid's coarse copy of its smoke as last read back from the card:
/// its buffer, corner (m), cell size (m), when, and 64 x 64 means
/// (kg/m3). Written by gpu.rs, read by `thick_at`.
#[allow(clippy::type_complexity)]
pub(crate) static MAPS: Mutex<Vec<(AssetId<ShaderBuffer>, (f64, f64), f64, std::time::Instant, Vec<f32>)>> = Mutex::new(Vec::new());
/// Grids (their buffers) whose predecessor's air has been copied in.
pub(crate) static REMAPPED: Mutex<Vec<AssetId<ShaderBuffer>>> = Mutex::new(Vec::new());

/// The buffer's size for a grid (bytes): its slots and the multigrid's
/// levels (pressure, right side, residual each).
pub(crate) fn buffer_floats() -> u64 {
    let n = N as u64;
    // (And 16 at the end: the grid's activity, shaders/smoke.wgsl.)
    // (And at the end: the coarse copy for the processor, 64 x 64, then 16
    // for the grid's activity: shaders/smoke.wgsl.)
    let mut total = SLOTS as u64 * n * n + MAP_N as u64 * MAP_N as u64 + 16;
    let mut l = n;
    while l >= MG_COARSEST as u64 {
        total += 4 * l * l;
        l /= 2;
    }
    total
}

pub struct SmokePlugin;

impl Plugin for SmokePlugin {
    fn build(&self, app: &mut App) {
        {
            let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
            shaders.insert(&STEP_SHADER, Shader::from_wgsl(include_str!("../shaders/smoke.wgsl"), "shaders/smoke.wgsl")).ok();
            shaders.insert(&DRAW_SHADER, Shader::from_wgsl(include_str!("../shaders/smoke_draw.wgsl"), "shaders/smoke_draw.wgsl")).ok();
            shaders.insert(&REMAP_SHADER, Shader::from_wgsl(include_str!("../shaders/smoke_remap.wgsl"), "shaders/smoke_remap.wgsl")).ok();
        }
        app.add_plugins(Material2dPlugin::<SmokeMaterial>::default()).init_resource::<Smoke>().add_systems(Startup, setup).add_systems(PostUpdate, step);
        // (DFT_GPUDIAG: the card's time for the 2D drawing passes, printed
        // every second; with DFT_SMOKENODRAW, the smoke's drawing hidden, the
        // difference is what drawing the smoke costs.)
        if dft_sim::flag!("DFT_GPUDIAG") {
            app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin).add_systems(Update, print_gpu_diag);
        }
        gpu::build(app);
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct DrawParams {
    a: Vec4,
    b: Vec4,
    c: Vec4,
    pa: UVec4,
    pb: UVec4,
    /// x: smoke's life (s); y: its fade (s); z: the grid's first cloud's
    /// radius (m); w: the ground's radius (m, from the middle).
    e: Vec4,
    /// x: the depth looked through, times a cloud's width (1); y: at most
    /// (m); z: dust's light stopped a kilogram where none was given (m²/kg).
    f: Vec4,
    /// x: the DUST palette's mean brightness; y: the rim's concentration
    /// (kg/m³); z: how many of `t` are used.
    g: Vec4,
    /// The body's ground colours dust has come off, as drawn.
    t: [Vec4; 8],
    /// x: optical depth (times light_k) over which a cloud shades from lit
    /// to darkest (`smoke_shade_tau`); y: how much hot smoke glows
    /// (`smoke_heat_glow`); z: how far lights in the smoke tint it
    /// (`smoke_lit`).
    h: Vec4,
    /// The colour lights in the smoke tint it toward (the ion beam's).
    lc: Vec4,
    /// x: how strongly fire's light up through the smoke tints it (`fire_sweep`).
    k: Vec4,
}

/// Lights in the smoke a frame, at most.
pub const LIGHTS_MOST: usize = 16;

/// The lights asked for this frame (taken by the next step): from, to,
/// strength, reach.
static LIGHTS: Mutex<Vec<Light>> = Mutex::new(Vec::new());

/// A light in the smoke: from, to, strength, reach, colour (0..1).
type Light = ((f64, f64), (f64, f64), f32, f64, [f32; 3]);

/// A light inside the smoke this frame: a stretch from `a` to `b` (m; a
/// point when the same), its strength (1 lights smoke next to it to the
/// light's colour), and how far it reaches (m). A bolt of lightning, an ion
/// beam's shaft (Benjamin, 12 Dec: "re-implement lightning where applicable
/// and its associated lighting"). The smoke between stops it, so only the
/// faces of the smoke that see it are lit (the step's `light` pass).
pub fn light(a: (f64, f64), b: (f64, f64), strength: f32, reach: f64) {
    light_col(a, b, strength, reach, crate::look::ION.at(0.3));
}

/// As `light`, in a colour of its own (0..1): a fire's, lighting the smoke over it from below.
/// Each grid's lit smoke takes the colour of the lights in it, by their strength.
pub fn light_col(a: (f64, f64), b: (f64, f64), strength: f32, reach: f64, rgb: [f32; 3]) {
    let mut l = LIGHTS.lock().unwrap_or_else(|e| e.into_inner());
    if l.len() < LIGHTS_MOST && strength > 0.0 {
        l.push((a, b, strength, reach.max(1.0), rgb));
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct SmokeMaterial {
    #[uniform(0)]
    d: DrawParams,
    #[storage(1, read_only)]
    fields: Handle<ShaderBuffer>,
    #[storage(2, read_only)]
    pal: Handle<ShaderBuffer>,
}

impl Material2d for SmokeMaterial {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(DRAW_SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(DRAW_SHADER)
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }

    fn specialize(_pipeline: &Material2dPipeline, descriptor: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _key: Material2dKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        let l = layout.0.get_layout(&[Mesh::ATTRIBUTE_POSITION.at_shader_location(0)])?;
        descriptor.vertex.buffers = vec![l];
        Ok(())
    }
}

fn setup(mut smoke: ResMut<Smoke>, mut meshes: ResMut<Assets<Mesh>>, mut buffers: ResMut<Assets<ShaderBuffer>>) {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]);
    smoke.quad = meshes.add(m);
    // The palettes, from look.rs's own (never copied into the shader):
    // FIRE, DUST, SOOT, STEAM, each its first entry and count.
    let mut data: Vec<f32> = Vec::new();
    let mut index = [0u32; 8];
    for (k, p) in [&crate::look::FIRE, &crate::look::DUST, &crate::look::SOOT, &crate::look::STEAM].iter().enumerate() {
        index[2 * k] = (data.len() / 4) as u32;
        index[2 * k + 1] = p.0.len() as u32;
        for c in p.0 {
            data.extend_from_slice(&[c[0], c[1], c[2], 1.0]);
        }
    }
    smoke.palettes = buffers.add(ShaderBuffer::from(data));
    smoke.dust_mean = crate::look::DUST.0.iter().map(|c| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]).sum::<f32>() / crate::look::DUST.0.len().max(1) as f32;
    smoke.pal_index = index;
}

#[allow(clippy::too_many_arguments)]
fn step(mut commands: Commands, mut smoke: ResMut<Smoke>, fleet: Res<crate::drones::Fleet>, view: Res<View>, run: Option<Res<crate::Run>>, body: Res<crate::Body>, mut buffers: ResMut<Assets<ShaderBuffer>>, mut materials: ResMut<Assets<SmokeMaterial>>, mut q: Query<&mut Visibility>, real: Res<Time<bevy::time::Real>>) {
    let _t0 = std::time::Instant::now();
    let _timer = CpuTimer(_t0);
    let mut sources = std::mem::take(&mut *QUEUE.lock().unwrap_or_else(|e| e.into_inner()));
    // (DFT_SMOKETEST=r,height,K: one hot blob of radius r m, `height` m over
    // the ground under the view, at K kelvin over the air, from game second
    // 30 for a second: the core alone, to test.)
    if let Some(t) = dft_sim::flag_text!("DFT_SMOKETEST") {
        let v: Vec<f64> = t.split(',').filter_map(|x| x.parse().ok()).collect();
        if v.len() == 3 && (30.0..31.0).contains(&fleet.clock) {
            let rr = view.x.hypot(view.y).max(1.0);
            let up = (view.x / rr, view.y / rr);
            let g = body.0.surface_radius(up.0, up.1) + v[1];
            sources.push(Source { fuel: 0.0, burn: 0.0, age0: 0.0, at: (up.0 * g, up.1 * g), r: v[0], dust: 0.0, soot: 0.002, steam: 0.0, heat: v[2] as f32, vel: (0.0, 0.0), take: 0.0, size: 10.0 * v[0] });
        }
    }
    let mut movers = std::mem::take(&mut *MOVERS.lock().unwrap_or_else(|e| e.into_inner()));
    // Fires in sight: their smoke and their heat, from each 8 m patch
    // burning. A burning cell of wood loses some 36 kg a second (data/
    // life.toml's rate 0.06 of its 600 kg), 1-2% of it going up as smoke
    // (soot and tar), about half a kilogram a second, into the patch's air
    // (`smoke_fire_k`, kg/m³ a second a burning cell); the flame's gas at
    // about 900 K over the air. Each asks room for its plume (300 m).
    {
        let dtf = fleet.step();
        if dtf > 0.0 {
            let k = crate::tune::screen("smoke_fire_k", 0.0005) as f32;
            let fires = FIRES.lock().unwrap_or_else(|e| e.into_inner());
            if dft_sim::flag!("DFT_SMOKEDBG") && (fleet.clock * 2.0).fract() < 0.02 && !fires.is_empty() {
                eprintln!("SMOKEDBG fires {} patches, {} cells burning", fires.len(), fires.iter().map(|f| f.2).sum::<f32>());
            }
            // (And its flames, as the fluid's own fire (docs/design/fluid-fire.md, stage 3,
            // "burning ground": Benjamin, 18 Dec, "make it work better with fire"): wood's gas
            // poured as fuel that burns in the air over the patch, rising on its own heat, a
            // few tongues a patch wandering over it from frame to frame, their room fine and
            // brief so the flames are drawn on fine cells. Nothing with no air.)
            let fk = crate::tune::screen("fire_ground_fuel", 0.01) as f32;
            let tongues = crate::tune::screen("fire_ground_tongues", 3.0).round().clamp(0.0, 8.0) as usize;
            let rise = crate::tune::screen("fire_ground_rise", 5.0) as f32;
            let fh = |a: f64, b: f64, c: u64| -> f64 {
                let h = (a.to_bits() ^ b.to_bits().rotate_left(17) ^ c.wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                ((h >> 11) as f64) / ((1u64 << 53) as f64)
            };
            let most = crate::tune::screen("fire_ground_most", 24.0).max(0.0) as usize;
            for (fi, &(x, y, n)) in fires.iter().enumerate() {
                sources.push(Source { fuel: 0.0, burn: 0.0, age0: 0.0, at: (x, y), r: 5.0, dust: 0.0, soot: k * n * dtf as f32, steam: 0.0, heat: 900.0, vel: (0.0, 0.0), take: FIRE_TAKE, size: 300.0 });
                // (The biggest patches light the smoke over them from below, and the ground round
                // them (fx::emit, the one lighting engine), in the fire's colour, each light eased
                // in and out over 0.3 s as patches come and go from the eight (the art critic, 18
                // Dec: they went on and off in one frame; the ground beside a flame stayed black).)
                let lk = crate::tune::screen("fire_smoke_light", 1.0) as f32;
                {
                    let target = if fi < 8 { lk * (0.25 * (n as f32).sqrt()).min(1.0) } else { 0.0 };
                    let key = ((x / 8.0).round() as i64, (y / 8.0).round() as i64);
                    let mut eased = FIRE_LIGHTS.lock().unwrap_or_else(|e| e.into_inner());
                    let e = eased.entry(key).or_insert((0.0, fleet.clock));
                    e.0 += (target - e.0) * (dtf as f32 / 0.3).min(1.0);
                    e.1 = fleet.clock;
                    let k = e.0;
                    drop(eased);
                    if k > 0.01 {
                        let rr = x.hypot(y).max(1.0);
                        let up = (x / rr, y / rr);
                        let c = crate::look::FIRE.at(0.4);
                        let at = (x + up.0 * 3.0, y + up.1 * 3.0);
                        // (Into the smoke only without the sweep from the burning gas, `fire_sweep`.)
                    if crate::tune::screen("fire_sweep", 0.0) <= 0.0 {
                        light_col(at, at, k, 30.0 + 4.0 * (n as f64).sqrt(), c);
                    }
                        crate::fx::emit(at.0, at.1, 10.0 + 2.0 * (n as f64).sqrt(), [c[0] * 255.0, c[1] * 255.0, c[2] * 255.0], 0.9 * k);
                    }
                }
                // (Flames over the biggest patches only (the list runs biggest first).)
                if fk <= 0.0 || vacuum() || fi >= most {
                    continue;
                }
                let rr = x.hypot(y).max(1.0);
                let (up, along) = ((x / rr, y / rr), (-y / rr, x / rr));
                let share = (n as f64).sqrt() / tongues.max(1) as f64;
                // (Each tongue wanders over the patch smoothly, at about 0.6 Hz, never re-rolled
                // each twelfth of a second (the art critic, 18 Dec: habit 23); only where the air is
                // open, never in the rock (fluid-fire choice 16).)
                let sn = |seed: u64, t: f64| -> f64 {
                    let (i, f) = (t.floor(), t - t.floor());
                    let f = f * f * (3.0 - 2.0 * f);
                    let a = fh(seed as f64, i, 7);
                    let b = fh(seed as f64, i + 1.0, 7);
                    a + (b - a) * f
                };
                let mirror = run.as_ref().map(|r| r.0.mirror.read_recursive());
                for t in 0..tongues {
                    let seed = (fh(x, y, t as u64) * 1e6) as u64;
                    let (u, v, w) = (sn(seed, fleet.clock * 0.6), sn(seed + 1, fleet.clock * 0.6 + 0.3), sn(seed + 2, fleet.clock * 0.9));
                    let (ox, oy) = (6.0 * (u - 0.5), 2.0 + 3.0 * v);
                    let at = (x + along.0 * ox + up.0 * oy, y + along.1 * ox + up.1 * oy);
                    if let Some(m) = mirror.as_ref() {
                        let c = (at.0.floor() as i64, at.1.floor() as i64);
                        let mat = m.get(c.0, c.1).unwrap_or_else(|| body.0.base_material(c.0, c.1));
                        let mats = &body.0.mats;
                        if mat != dft_sim::materials::VACUUM && mats.get(mat).state != dft_sim::materials::State::Gas && !mats.get(mat).name.starts_with("flora ") {
                            continue;
                        }
                    }
                    let r = 1.2 + 1.3 * w + 0.15 * (n as f64).sqrt();
                    let lean = (2.0 * (u - 0.5)) as f32;
                    sources.push(Source { fuel: fk * share as f32 * dtf as f32, burn: 4.0, age0: -1.0, at, r, dust: 0.0, soot: 0.0, steam: 0.0, heat: crate::tune::screen("fire_ground_heat", 700.0) as f32, vel: ((up.0 as f32) * rise + (along.0 as f32) * lean, (up.1 as f32) * rise + (along.1 as f32) * lean), take: 0.35, size: 0.0 });
                }
                let mut q = CLAIMS_IN.lock().unwrap_or_else(|e| e.into_inner());
                if q.len() < CLAIMS_MOST {
                    q.push(Claim { lo: (x - 60.0, y - 60.0), hi: (x + 60.0, y + 60.0), t: fleet.clock, born: None, feed_s: 0.0, keep: Some(10.0), fine: true });
                }
            }
            // (Patches gone out: their light eased away, never cut.)
            {
                let mut eased = FIRE_LIGHTS.lock().unwrap_or_else(|e| e.into_inner());
                let clock = fleet.clock;
                eased.retain(|&(i, j), e| {
                    if e.1 < clock {
                        e.0 -= e.0 * (dtf as f32 / 0.3).min(1.0);
                        e.1 = clock;
                        if e.0 > 0.01 {
                            let (x, y) = (i as f64 * 8.0, j as f64 * 8.0);
                            let rr = x.hypot(y).max(1.0);
                            let at = (x + x / rr * 3.0, y + y / rr * 3.0);
                            let c = crate::look::FIRE.at(0.4);
                            if crate::tune::screen("fire_sweep", 0.0) <= 0.0 {
                                light_col(at, at, e.0, 30.0, c);
                            }
                            crate::fx::emit(at.0, at.1, 10.0, [c[0] * 255.0, c[1] * 255.0, c[2] * 255.0], 0.9 * e.0);
                        }
                    }
                    e.0 > 0.01
                });
            }
        }
    }
    let Some(run) = run else { return };
    let now = fleet.clock;
    // The blast fronts still running, and the ground's dust they raise where
    // they cross it: where the overpressure is over 7 kPa (enough to lift
    // loose ground), more the harder, thrown out with the air behind.
    let shove = crate::tune::spectacle(dft_sim::spectacle::Part::SmokeShove) as f32;
    let curl = crate::tune::spectacle(dft_sim::spectacle::Part::ShockCurl) as f32;
    // (Where each is, not its table: cloned every frame, 240 KB each.)
    struct Live {
        at: (f64, f64),
        tnt_kg: f64,
    }
    let fronts: Vec<(Live, f64)> = {
        let mut ps = PULSES.lock().unwrap_or_else(|e| e.into_inner());
        ps.retain(|p| p.front(now).is_some() || now < p.t0);
        ps.iter().filter_map(|p| p.front(now).map(|r| (Live { at: p.at, tnt_kg: p.tnt_kg }, r))).collect()
    };
    let dtf = fleet.step();
    // The swarm's drones flying near the view, as bodies through the air
    // (stage 4): each drags the air in its cell toward its own speed at its
    // drag ½ρC_dAv² over that air's mass (a 2 m drone, C_d 1), times the
    // lever's `mover_wake`; overlapping, a flock's add up.
    if dtf > 0.0 {
        let wake = crate::tune::spectacle(dft_sim::spectacle::Part::MoverWake);
        let (l, b, r, t) = view.bounds();
        let (mw, mh) = (0.5 * (r - l), 0.5 * (t - b));
        let stride = (fleet.legs.len() / MOVERS_MOST).max(1);
        for leg in fleet.legs.iter().step_by(stride) {
            if leg.state > 2 || movers.len() >= MOVERS_MOST {
                continue;
            }
            let p1 = fleet.paths.at(leg, now);
            if p1.0 < l - mw || p1.0 > r + mw || p1.1 < b - mh || p1.1 > t + mh {
                continue;
            }
            let p0 = fleet.paths.at(leg, now - 0.05);
            let vel = ((p1.0 - p0.0) / 0.05, (p1.1 - p0.1) / 0.05);
            let speed = vel.0.hypot(vel.1);
            if speed < 1.0 {
                continue;
            }
            let h = MOVER_H;
            let rate = 0.5 * 1.0 * 4.0 * speed / (h * h * h) * wake * stride as f64;
            movers.push(Mover { at: p1, r: 2.0 * wake.sqrt(), vel: (vel.0 as f32, vel.1 as f32), rate: rate as f32 });
        }
        // (And the cutters that are slots, as drawn: flockflow.rs
        // `note_movers`.)
        for &(at, vel, n) in &fleet.flow.movers {
            if movers.len() >= MOVERS_MOST {
                break;
            }
            let speed = (vel.0 as f64).hypot(vel.1 as f64);
            let h = MOVER_H;
            let rate = 0.5 * 1.0 * 4.0 * speed / (h * h * h) * wake * n as f64;
            movers.push(Mover { at, r: 2.0 * wake.sqrt(), vel, rate: rate as f32 });
        }
    }
    let mirror_fronts = Some(run.0.clone());
    for (p, r) in &fronts {
        let dp = overpressure(*r, p.tnt_kg);
        // (From 7 kPa, which lifts loose ground, to 300 kPa: inside that the
        // crater's own throw and the fireball have it.)
        // (And no air, no front to lift anything.)
        if !(7_000.0..300_000.0).contains(&dp) || dtf <= 0.0 || vacuum() {
            continue;
        }
        let (u, _) = behind_front(dp);
        let rr = p.at.0.hypot(p.at.1).max(1.0);
        let a0 = p.at.1.atan2(p.at.0);
        for side in [-1.0, 1.0] {
            let a = a0 + side * r / rr;
            let (ux, uy) = (a.cos(), a.sin());
            let g = body.0.surface_radius(ux, uy) + 2.0;
            let (tx, ty) = (-uy * side, ux * side);
            // (Nothing off water or ice: a front's wind, tens of m/s for a
            // fraction of a second, lifts no spray; a band of it stood along
            // the whole sea for a minute: the accuracy critic, 12 Dec.)
            if let Some(sh) = mirror_fronts.as_ref() {
                let mirror = sh.mirror.read_recursive();
                if matches!(ground_dust((ux * g, uy * g), &mirror, &body.0), GroundDust::Steam) {
                    continue;
                }
            }
            let k = ((dp / 1e5).min(3.0) * dtf) as f32;
            let v = (0.5 * u).min(50.0);
            sources.push(Source { fuel: 0.0, burn: 0.0, age0: 0.0, at: (ux * g, uy * g), r: (0.05 * r).clamp(6.0, 200.0), dust: 0.02 * k, soot: 0.0, steam: 0.0, heat: 0.0, vel: ((tx * v) as f32, (ty * v) as f32), take: 0.15, size: 0.0 });
        }
    }
    // The room live smoke has asked for: blasts' (from `pulse`) and each
    // source's own, kept for smoke's life after it was last asked for.
    // (DFT_SMOKE_AIR_EVERYWHERE=1: the air's rules on airless bodies too, as
    // it was, to film the difference.)
    VACUUM.store(body.0.spec.atmosphere_m <= 0.0 && !dft_sim::flag!("DFT_SMOKE_AIR_EVERYWHERE"), std::sync::atomic::Ordering::Relaxed);
    let life = life_s();
    {
        let Smoke { claims, .. } = &mut *smoke;
        // (Kept as long as their smoke can live: its clock may run slow.)
        let most = life_most_s();
        claims.retain(|c| now - c.t < c.keep.unwrap_or(c.feed_s + most + 1.0) && c.t <= now + 5.0);
        for c in std::mem::take(&mut *CLAIMS_IN.lock().unwrap_or_else(|e| e.into_inner())) {
            add_claim(claims, Claim { t: c.t.max(now - 1.0), ..c });
        }
        for s in sources.iter().filter(|s| s.size > 0.0) {
            let k = 0.5 * s.size;
            add_claim(claims, Claim { lo: (s.at.0 - k, s.at.1 - k), hi: (s.at.0 + k, s.at.1 + k), t: now, born: None, feed_s: 0.0, keep: None, fine: false });
        }
    }
    // The room in clusters: claims whose boxes, each widened by an eighth of
    // its size either side, touch are one cluster, one grid, one air. Far
    // apart (blasts on opposite sides of a body) they get grids of their own,
    // each on the finest cells its room allows, instead of one grid spanning
    // both on coarse cells; when two clusters' grids would overlap, one grid
    // holding both takes over, both airs copied into it (12 Dec, the budget
    // pass: the smoke made adaptable for use across the game).
    // The smoke holds its own room (Benjamin, 18 Dec: "smoke stops at invisible walls" while
    // scrolling; "smoke also seems to apply different resolutions even at the same zoom level"):
    // each grid asks again for the box round the visible smoke in it, as its coarse copy last
    // read back shows it, with `smoke_hold_pad` cells to spare. Rooms were only what blasts,
    // fires, stacks and wisps asked for when they poured: smoke that drifted or rose out of them
    // ran into the grid's edge and drained away at a straight line, and when those claims
    // lapsed a smaller, finer grid took over and everything outside it was lost (grids of 0.5,
    // 4, 0.5, 2, 0.5, 1 and 2 m a cell in turn over one Accumulator in ten minutes, filmed).
    // Now a grid is never replaced by one that leaves its visible smoke out, and drifting smoke
    // takes its grid with it.
    {
        let hold = crate::tune::screen("smoke_hold_ext", 2e-4) as f32;
        let pad_cells = crate::tune::screen("smoke_hold_pad", 24.0);
        let maps = MAPS.lock().unwrap_or_else(|e| e.into_inner());
        let n = MAP_N as usize;
        // (DFT_SMOKEWALLS: once a game second, how many of the coarse copies' cells in view hold
        // visible smoke in their grid's draining edge (its outer `smoke_edge_cells`): an
        // invisible wall on screen.)
        if dft_sim::flag!("DFT_SMOKEWALLS") && (now.fract() < fleet.step().max(1e-3)) {
            let (l, b, r, t) = view.bounds();
            let edge_cells = crate::tune::screen("smoke_edge_cells", 16.0);
            let mut walls = 0;
            let mut seen = 0;
            for g in &smoke.grids {
                let Some((_, corner, h, _, m)) = maps.iter().find(|m| m.0 == g.buffer.id()).filter(|m| m.4.len() >= n * n) else { continue };
                let cell = h * (N as f64 / n as f64);
                let band = (edge_cells / (N as f64 / n as f64)).ceil() as usize;
                for j in 0..n {
                    for i in 0..n {
                        let v = m[j * n + i];
                        let (x, y) = (corner.0 + (i as f64 + 0.5) * cell, corner.1 + (j as f64 + 0.5) * cell);
                        if !(v > 2e-4 && v < 1e9) || x < l || x > r || y < b || y > t {
                            continue;
                        }
                        seen += 1;
                        if i < band || j < band || i >= n - band || j >= n - band {
                            walls += 1;
                        }
                    }
                }
            }
            eprintln!("SMOKEWALLS t {now:.0} in view: {seen} smoky patches, {walls} at a grid's draining edge; grids {:?}", smoke.grids.iter().map(|g| g.h()).collect::<Vec<_>>());
        }
        let mut asks: Vec<(AssetId<ShaderBuffer>, Claim)> = Vec::new();
        let on = crate::tune::screen("smoke_hold", 1.0) > 0.5;
        let near = {
            let (l, b, r, t) = view.bounds();
            let k = crate::tune::screen("smoke_hold_view", 0.5);
            let (mw, mh) = ((r - l) * k, (t - b) * k);
            ((l - mw, b - mh), (r + mw, t + mh))
        };
        for g in smoke.grids.iter().filter(|_| on) {
            let id = g.buffer.id();
            let Some((_, corner, h, _, m)) = maps.iter().find(|m| m.0 == id).filter(|m| m.3.elapsed().as_secs_f64() < 1.0 && m.4.len() >= n * n) else {
                // (No fresh copy yet (a new grid): what it held before stands.)
                if let Some(old) = smoke.holds.iter().find(|h| h.0 == id) {
                    asks.push(*old);
                }
                continue;
            };
            let (mut i0, mut j0, mut i1, mut j1) = (n, n, 0usize, 0usize);
            for j in 0..n {
                for i in 0..n {
                    let v = m[j * n + i];
                    if v > hold && v < 1e9 {
                        i0 = i0.min(i);
                        j0 = j0.min(j);
                        i1 = i1.max(i);
                        j1 = j1.max(j);
                    }
                }
            }
            if i0 > i1 {
                continue;
            }
            let cell = h * (N as f64 / n as f64);
            let pad = pad_cells * h;
            let (lo, hi) = ((corner.0 + i0 as f64 * cell - pad, corner.1 + j0 as f64 * cell - pad), (corner.0 + (i1 + 1) as f64 * cell + pad, corner.1 + (j1 + 1) as f64 * cell + pad));
            // (Only near the view: within `smoke_hold_view` of the view's size round it. Smoke
            // far off screen may drain at its grid's edge where nobody sees it; held everywhere,
            // the lava fires' and stacks' smoke spread over kilometres held one grid of 16 to
            // 32 m cells over all of it, and the furnace's flame was drawn a blob (18 Dec,
            // filmed).)
            let (lo, hi) = ((lo.0.max(near.0 .0), lo.1.max(near.0 .1)), (hi.0.min(near.1 .0), hi.1.min(near.1 .1)));
            if lo.0 >= hi.0 || lo.1 >= hi.1 {
                continue;
            }
            asks.push((id, Claim { lo, hi, t: now, born: None, feed_s: 0.0, keep: Some(HOLD_KEEP_S), fine: g.fine }));
        }
        drop(maps);
        // (Grids gone: what they held stands a little longer, for whatever took over.)
        for old in &smoke.holds {
            if now - old.1.t < HOLD_KEEP_S && !smoke.grids.iter().any(|g| g.buffer.id() == old.0) {
                asks.push(*old);
            }
        }
        if dft_sim::flag!("DFT_SMOKEDBG") && (now * 2.0).fract() < 0.02 {
            for (_, c) in &asks {
                eprintln!("SMOKEDBG holds {:.0} x {:.0} m at ({:.0}, {:.0}) fine {}", c.hi.0 - c.lo.0, c.hi.1 - c.lo.1, c.lo.0, c.lo.1, c.fine);
            }
        }
        smoke.holds = asks;
    }
    {
        let want = view.mpp * crate::tune::screen("smoke_cell_px", 1.0);
        let r = LADDER.iter().position(|&h| h >= want - 1e-6).unwrap_or(RUNG_COARSE_MOST).min(RUNG_COARSE_MOST);
        FINE_FLOOR.store(r as u32, std::sync::atomic::Ordering::Relaxed);
    }
    let clusters = {
        let mut all = smoke.claims.clone();
        all.extend(smoke.holds.iter().map(|h| h.1));
        cluster_rooms(&all)
    };
    // Each cluster's grid: one already holding it, or a new one taking over
    // the air of every grid it overlaps. Grids holding no cluster are let go
    // (their smoke has lived out its life).
    let mut retire = Vec::new();
    let mut keep: Vec<Grid> = Vec::new();
    let mut old: Vec<Grid> = std::mem::take(&mut smoke.grids);
    for &((lo, hi), fine) in &clusters {
        // (A grid of only wisps doesn't take in other room: too fine, and
        // on the wisps' clock.)
        if let Some(i) = old.iter().position(|g| g.holds(lo, hi) && (fine || !g.fine)) {
            keep.push(old.swap_remove(i));
            continue;
        }
        let rung = rung_for((hi.0 - lo.0).max(hi.1 - lo.1), fine);
        let h = LADDER[rung];
        let span = N as f64 * h;
        let mid = (0.5 * (lo.0 + hi.0), 0.5 * (lo.1 + hi.1));
        let corner = (((mid.0 - 0.5 * span) / h).floor() * h, ((mid.1 - 0.5 * span) / h).floor() * h);
        let overlaps = |g: &Grid| {
            let gs = N as f64 * g.h();
            g.corner.0 < corner.0 + span && corner.0 < g.corner.0 + gs && g.corner.1 < corner.1 + span && corner.1 < g.corner.1 + gs
        };
        let mut from = Vec::new();
        for list in [&mut old, &mut keep] {
            let mut i = 0;
            while i < list.len() {
                if overlaps(&list[i]) {
                    from.push(list.swap_remove(i));
                } else {
                    i += 1;
                }
            }
        }
        let buffer = buffers.add(ShaderBuffer::with_size(buffer_floats() * 4, RenderAssetUsages::RENDER_WORLD));
        let material = materials.add(SmokeMaterial { d: DrawParams::default(), fields: buffer.clone(), pal: smoke.palettes.clone() });
        let entity = commands.spawn((Mesh2d(smoke.quad.clone()), MeshMaterial2d(material.clone()), Transform::from_xyz(0.0, 0.0, crate::tune::screen("smoke_z", Z as f64) as f32), bevy::camera::visibility::NoFrustumCulling, Visibility::Visible)).id();
        let front = materials.add(SmokeMaterial { d: DrawParams::default(), fields: buffer.clone(), pal: smoke.palettes.clone() });
        let front_entity = commands.spawn((Mesh2d(smoke.quad.clone()), MeshMaterial2d(front.clone()), Transform::from_xyz(0.0, 0.0, Z_FRONT), bevy::camera::visibility::NoFrustumCulling, Visibility::Visible)).id();
        let over = materials.add(SmokeMaterial { d: DrawParams::default(), fields: buffer.clone(), pal: smoke.palettes.clone() });
        let over_entity = commands.spawn((Mesh2d(smoke.quad.clone()), MeshMaterial2d(over.clone()), Transform::from_xyz(0.0, 0.0, Z_OVER), bevy::camera::visibility::NoFrustumCulling, Visibility::Visible)).id();
        let r0 = from.first().map(|g| g.r0).or_else(|| sources.iter().find(|s| s.size > 0.0).map(|s| s.r)).unwrap_or(10.0);
        let remap_from: Vec<(Handle<ShaderBuffer>, (f64, f64), f64)> = from.iter().map(|g| (g.buffer.clone(), g.corner, g.h())).collect();
        if dft_sim::flag!("DFT_SMOKEDBG") {
            eprintln!("SMOKEDBG grid {:.0} m cells at ({:.0}, {:.0}), room {:.0} x {:.0} m, from {:?}", h, corner.0, corner.1, hi.0 - lo.0, hi.1 - lo.1, from.iter().map(|g| g.h()).collect::<Vec<_>>());
        }
        let blast_fed = from.iter().map(|g| g.blast_fed).fold(f64::NEG_INFINITY, f64::max);
        retire.extend(from);
        keep.push(Grid { rung, corner, buffer, material, entity, front, front_entity, over, over_entity, walls_job: None, walls_t: f64::NEG_INFINITY, age: 0.0, frames: 0, last_fed: now, r0, remap_from, fine, blast_fed, owed_off: 0.0, step_box: [0; 4], box_since: None, sent_box: [0; 4] });
    }
    retire.extend(old);
    smoke.grids = keep;
    for g in retire {
        commands.entity(g.entity).despawn();
        commands.entity(g.front_entity).despawn();
        commands.entity(g.over_entity).despawn();
        smoke.retiring.push((g.buffer.clone(), g.over, 30));
        smoke.retiring.push((g.buffer.clone(), g.front, 30));
        smoke.retiring.push((g.buffer, g.material, 30));
    }
    // (Taken-over grids' buffers let go once their air has been copied.)
    {
        let mut gone = Vec::new();
        smoke.retiring.retain_mut(|(b, m, k)| {
            *k = k.saturating_sub(1);
            if *k == 0 {
                gone.push((b.clone(), m.clone()));
            }
            *k > 0
        });
        for (b, m) in gone {
            buffers.remove(&b);
            materials.remove(&m);
        }
    }
    // (Smoke only where the grid reaches: a blast front lifts dust out past
    // the room it asked for only inside the grid.)
    {
        let areas: Vec<((f64, f64), f64)> = smoke.grids.iter().map(|g| (g.corner, N as f64 * g.h())).collect();
        let inside = |s: &Source| areas.iter().any(|(c, span)| s.at.0 > c.0 && s.at.1 > c.1 && s.at.0 < c.0 + span && s.at.1 < c.1 + span);
        sources.retain(inside);
        smoke.pending.retain(inside);
    }
    // Steps owed: whole 1/60 s, at most STEPS_MOST a frame, longer past
    // that up to STEP_LONGEST; further behind, late (and logged).
    smoke.owed += fleet.step();
    let mut steps: Vec<f32> = Vec::new();
    if smoke.owed >= STEP_S - 1e-9 {
        let n = ((smoke.owed + 1e-9) / STEP_S).floor() as usize;
        // (After a slow frame (past 20 ms), fewer longer steps rather than
        // more of them: more steps made the next frame slower still; the
        // code review of 14 Dec 2026. As long as each stays within
        // STEP_LONGEST.)
        let slow = real.delta_secs_f64() > 0.020;
        if slow && n > 1 && smoke.owed / STEP_LONGEST < n as f64 {
            let k = ((smoke.owed / STEP_LONGEST).ceil() as usize).clamp(1, STEPS_MOST);
            let dt = (smoke.owed / k as f64).min(STEP_LONGEST);
            steps = vec![dt as f32; k];
            smoke.owed -= k as f64 * dt;
        } else if n <= STEPS_MOST {
            steps = vec![STEP_S as f32; n];
            smoke.owed -= n as f64 * STEP_S;
        } else {
            let dt = (smoke.owed / STEPS_MOST as f64).min(STEP_LONGEST);
            steps = vec![dt as f32; STEPS_MOST];
            smoke.owed -= STEPS_MOST as f64 * dt;
        }
    }
    if smoke.owed > 1.0 {
        smoke.owed = 0.0;
    }
    smoke.lag = smoke.owed;
    // (Smoke put in on a frame with no step waits for the next: thrown away,
    // most of it was lost above 60 frames a second: the accuracy critic.)
    if steps.is_empty() {
        smoke.pending.append(&mut sources);
    } else if !smoke.pending.is_empty() {
        let mut p = std::mem::take(&mut smoke.pending);
        p.append(&mut sources);
        sources = p;
    }
    *STATS.lock().unwrap_or_else(|e| e.into_inner()) = (smoke.grids.len(), fronts.len(), smoke.owed, steps.len());
    if dft_sim::flag!("DFT_SMOKEDBG") && (!sources.is_empty() || (now * 2.0).fract() < 0.02) {
        eprintln!("SMOKEDBG t {now:.2} sources {} grids {} steps {:?} first {:?}", sources.len(), smoke.grids.len(), steps, sources.first());
    }
    let (l, b, r, t) = view.bounds();
    let gk = {
        let p = dft_sim::bodies::pull(&body.0, view.x, view.y);
        p.0.hypot(p.1) / 9.81
    };
    let tune = [
        crate::tune::screen("smoke_curl", 0.25) as f32,
        // (No air: nothing to float in, and heat radiated all the way down
        // in `smoke_vacuum_cool_s`, marked for the step by its sign.)
        if vacuum() { 0.0 } else { crate::tune::screen("smoke_buoy", 1.0) as f32 },
        if vacuum() { -(crate::tune::screen("smoke_vacuum_cool_s", 1.0) as f32) } else { crate::tune::screen("smoke_cool_s", 3.0) as f32 },
        // (Dust's fall speed as Stokes's, with the body's pull.)
        (crate::tune::screen("smoke_settle", 0.6) * crate::tune::spectacle(dft_sim::spectacle::Part::Fallout) * gk) as f32,
        crate::tune::screen("smoke_light_k", 0.08) as f32,
        crate::tune::screen("smoke_grain_m", 40.0) as f32,
        crate::tune::screen("smoke_expand", 1.0) as f32,
        crate::tune::screen("smoke_entrain", 0.1) as f32,
    ];
    let opacity = crate::tune::screen("smoke_depth", 30.0) as f32;
    // (Three seconds: at six a big cloud's grain stretched into wood-grain
    // streaks between restarts.)
    let grain_cycle = crate::tune::screen("smoke_grain_s", 3.0);
    let mut frames = Vec::new();
    // Which grid each source goes into: the finest covering it.
    let mut owner: std::collections::HashMap<(i64, i64), (i64, i64)> = std::collections::HashMap::new();
    for s in &sources {
        if let Some(g) = smoke.grids.iter().filter(|g| g.contains(s.at, s.r)).min_by(|a, b| a.h().total_cmp(&b.h())) {
            owner.insert(((s.at.0 * 8.0) as i64, (s.at.1 * 8.0) as i64), g.corner_key());
        }
    }
    for g in smoke.grids.iter_mut() {
        let k = g.corner_key();
        if owner.values().any(|&o| o == k) {
            g.last_fed = now;
        }
    }
    let front_b = crate::tune::screen("smoke_front_b", 2.5) as f32;
    let edge = crate::tune::screen("smoke_edge_cells", 16.0) as f32;
    let fade = fade_s();
    let Smoke { grids, pal_index, claims, tints, dust_mean, .. } = &mut *smoke;
    {
        let done = REMAPPED.lock().unwrap_or_else(|e| e.into_inner());
        for g in grids.iter_mut() {
            if done.contains(&g.buffer.id()) {
                g.remap_from.clear();
            }
        }
    }
    // (The lights asked for since the last drawing: smoke::light.)
    let lights: Vec<Light> = std::mem::take(&mut *LIGHTS.lock().unwrap_or_else(|e| e.into_inner()));
    for g in grids.iter_mut() {
        let h = g.h();
        let span = N as f64 * h;
        // Its own steps (Benjamin, 18 Dec: "Optimize it"): a grid out of sight with nothing put
        // in it this frame and no blast front crossing it is stepped every `smoke_off_every`
        // frames, its time owed taken in steps no longer than STEP_LONGEST; one with no smoke
        // at all, not at all till something is put in it. Each step of a grid costs the card
        // its fixed overhead for some 140 passes, near 2 ms, smoke or not.
        let steps: Vec<f32> = {
            let fed_now = owner.values().any(|&o| o == g.corner_key());
            let pulsing = fronts.iter().any(|(p, r)| (p.at.0 - (g.corner.0 + 0.5 * span)).hypot(p.at.1 - (g.corner.1 + 0.5 * span)) - r <= 0.75 * span);
            let near = {
                let (mw, mh) = (0.5 * (r - l), 0.5 * (t - b));
                g.corner.0 < r + mw && g.corner.0 + span > l - mw && g.corner.1 < t + mh && g.corner.1 + span > b - mh
            };
            let empty = {
                let maps = MAPS.lock().unwrap_or_else(|e| e.into_inner());
                maps.iter().find(|m| m.0 == g.buffer.id() && m.3.elapsed().as_secs_f64() < 3.0).is_some_and(|m| m.4.iter().take((MAP_N * MAP_N) as usize).all(|&v| !(v > 1e-9)))
            };
            let every = crate::tune::screen("smoke_off_every", 1.0).round().max(1.0);
            if dft_sim::flag!("DFT_SMOKEBOX") && (now.fract() < fleet.step().max(1e-3)) {
                eprintln!("SMOKESTEP t {now:.0} grid {:.1} m: fed {fed_now} front {pulsing} near {near} empty {empty}", h);
            }
            let owed_now: f64 = steps.iter().map(|&d| d as f64).sum();
            if every <= 1.0 || fed_now || pulsing || !g.remap_from.is_empty() {
                // (Stepped now, with any time owed first.)
                let mut v = Vec::new();
                if g.owed_off > 1e-6 {
                    let k = (g.owed_off / STEP_LONGEST).ceil().max(1.0);
                    v.extend(std::iter::repeat_n((g.owed_off / k) as f32, k as usize));
                    g.owed_off = 0.0;
                }
                v.extend_from_slice(&steps);
                v
            } else if near {
                // (In or near the view, always stepped: tested before `empty`, so a puff in a
                // grid read empty a moment ago never stands still (the performance critic).)
                let mut v = Vec::new();
                if g.owed_off > 1e-6 {
                    let k = (g.owed_off / STEP_LONGEST).ceil().max(1.0);
                    v.extend(std::iter::repeat_n((g.owed_off / k) as f32, k as usize));
                    g.owed_off = 0.0;
                }
                v.extend_from_slice(&steps);
                v
            } else if empty && now - g.last_fed > 2.0 {
                g.owed_off = 0.0;
                Vec::new()
            } else {
                g.owed_off += owed_now;
                if g.owed_off + 1e-9 >= every * STEP_S {
                    let k = (g.owed_off / STEP_LONGEST).ceil().max(1.0);
                    let v = vec![(g.owed_off / k) as f32; k as usize];
                    g.owed_off = 0.0;
                    v
                } else {
                    Vec::new()
                }
            }
        };
        // The ground as walls: worked out off the frame, again every two
        // seconds (a blast's ground changes).
        let mut walls = None;
        if let Some(job) = g.walls_job.clone() {
            let done = job.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(w) = done {
                walls = Some(w);
                g.walls_job = None;
            }
        } else if now - g.walls_t > if now - g.last_fed < 30.0 { 2.0 } else { 15.0 } || g.walls_t > now {
            g.walls_t = now;
            let job = Arc::new(Mutex::new(None));
            g.walls_job = Some(job.clone());
            let (sh, pl, corner) = (run.0.clone(), body.0.clone(), g.corner);
            crate::sim::job_pool().spawn(move || {
                let n = N as usize;
                let mut w = vec![0.0f32; n * n];
                // (Each cell's four looks counted, then the cells along the
                // ground (looks mixed, or a neighbour different) looked at
                // again 16 x 16 for the drawing's fine mask; the rest all one.)
                let mut looks = vec![0u8; n * n];
                for j in 0..n {
                    // (The world's copy locked a row at a time: held for the
                    // whole grid, the simulation and the frame waited on it,
                    // a 60 ms frame every two seconds.)
                    let mirror = sh.mirror.read();
                    let open = |x: f64, y: f64| {
                        let (cx, cy) = (x.floor() as i64, y.floor() as i64);
                        mirror.get(cx, cy).unwrap_or_else(|| pl.base_material(cx, cy)) == dft_sim::materials::VACUUM
                    };
                    for i in 0..n {
                        let (x, y) = (corner.0 + (i as f64 + 0.5) * h, corner.1 + (j as f64 + 0.5) * h);
                        // (Ground if most of four looks in it are.)
                        let q = 0.25 * h;
                        let solid = [(-q, -q), (q, -q), (-q, q), (q, q)].iter().filter(|o| !open(x + o.0, y + o.1)).count();
                        looks[j * n + i] = solid as u8;
                        w[j * n + i] = if solid >= 3 { 1.0 } else { 0.0 };
                    }
                }
                const SUB: usize = 16;
                const WORDS: usize = SUB * SUB / 32;
                let mut fine = vec![0u32; WORDS * n * n];
                for j in 0..n {
                    let mirror = sh.mirror.read();
                    let open = |x: f64, y: f64| {
                        let (cx, cy) = (x.floor() as i64, y.floor() as i64);
                        mirror.get(cx, cy).unwrap_or_else(|| pl.base_material(cx, cy)) == dft_sim::materials::VACUUM
                    };
                    for i in 0..n {
                        let k = looks[j * n + i];
                        let edge = k != 0 && k != 4 || [(1i64, 0i64), (-1, 0), (0, 1), (0, -1)].iter().any(|&(di, dj)| {
                            let (ii, jj) = (i as i64 + di, j as i64 + dj);
                            ii >= 0 && jj >= 0 && (ii as usize) < n && (jj as usize) < n && (looks[jj as usize * n + ii as usize] == 4) != (k == 4)
                        });
                        let mut words = [if !edge && k == 4 { u32::MAX } else { 0 }; WORDS];
                        if edge {
                            for sy in 0..SUB {
                                for sx in 0..SUB {
                                    let (x, y) = (corner.0 + (i as f64 + (sx as f64 + 0.5) / SUB as f64) * h, corner.1 + (j as f64 + (sy as f64 + 0.5) / SUB as f64) * h);
                                    if !open(x, y) {
                                        let b = sy * SUB + sx;
                                        words[b / 32] |= 1 << (b % 32);
                                    }
                                }
                            }
                        }
                        for (wi, v) in words.iter().enumerate() {
                            fine[wi * n * n + j * n + i] = *v;
                        }
                    }
                }
                w.extend(fine.into_iter().map(f32::from_bits));
                *job.lock().unwrap_or_else(|e| e.into_inner()) = Some(w);
            });
        }
        // What acts on it, in its own metres from its corner: first what acts
        // on every step (blast fronts reaching it, bodies in it), then the
        // sources, put in once.
        let mut mine: Vec<[f32; 20]> = Vec::new();
        for (p, r) in &fronts {
            let d = (p.at.0 - (g.corner.0 + 0.5 * span)).hypot(p.at.1 - (g.corner.1 + 0.5 * span));
            if d - r > 0.75 * span {
                continue;
            }
            let (u, front) = behind_front(overpressure(*r, p.tnt_kg));
            // (The lever's `smoke_shove` scales how far a front moves smoke
            // by how long its wind blows, at the real wind's speed: a longer,
            // slower push, its air's energy growing as the lever, not its cube
            // (by speed and length both, the movie end held up to three times
            // the blast's whole energy as wind: the accuracy critic, 12 Dec).
            // At most ten times real: a front's shell holds a few per cent of
            // the blast's energy as wind, so ten keeps it under a third.)
            let k = (shove as f64).clamp(0.0, 10.0);
            let l = C0 * positive_s(*r, p.tnt_kg) * k;
            mine.push([(p.at.0 - g.corner.0) as f32, (p.at.1 - g.corner.1) as f32, *r as f32, u as f32, l as f32, front as f32, g.age as f32, curl, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        }
        let npulse = mine.len();
        // (Fed by a blast: its fronts crossing, or a blast under
        // `smoke_fed_s` old in it; not fires, which pour steadily and
        // whose smoke ages as it drifts off.)
        let fed = npulse > 0 || claims.iter().any(|c| c.born.is_some_and(|t| now - t < c.feed_s) && g.contains((0.5 * (c.lo.0 + c.hi.0), 0.5 * (c.lo.1 + c.hi.1)), 0.0));
        if fed {
            g.blast_fed = now;
        }
        // (Smoke's slow clock only while a blast feeds the grid and for `smoke_busy_hold_s`
        // after, easing to the full clock over as long again: past that, whatever stirs its air
        // (a walking Accumulator, its stacks, fires, cutters), its smoke ages fully. Against a
        // blast's peak stirring falling away over minutes, steady stirring soon counted as
        // busy, the clock ran at a fifth, and a soak's smoke piled up for minutes over the view
        // (18 Dec, filmed; Benjamin: "check some long haul observation of smoke").)
        let busy_eff = {
            let hold = crate::tune::screen("smoke_busy_hold_s", 60.0).max(1.0);
            let k = ((now - g.blast_fed - hold) / hold).clamp(0.0, 1.0);
            let k = k * k * (3.0 - 2.0 * k);
            busy_rate() + (1.0 - busy_rate()) * k
        };
        // (Bodies merged by place, cells four across, at most BODIES_MOST a
        // grid; every cell's step looks at each, and an ion beam's chunks
        // and a swarm sent thousands: frames of 250 ms.)
        let mut bodies: std::collections::HashMap<(i64, i64), [f32; 20]> = std::collections::HashMap::new();
        for m in &movers {
            if !g.contains(m.at, 0.0) {
                continue;
            }
            let key = (((m.at.0 - g.corner.0) / (4.0 * h)).floor() as i64, ((m.at.1 - g.corner.1) / (4.0 * h)).floor() as i64);
            let e = bodies.entry(key).or_insert([(m.at.0 - g.corner.0) as f32, (m.at.1 - g.corner.1) as f32, (2.0 * h) as f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
            // (Callers give the rate for an 8 m cell's air; this grid's cells
            // hold (h/8)³ as much: the accuracy critic, 11 Dec.)
            let rate = m.rate * (MOVER_H / h).powi(3) as f32;
            let w = e[3] + rate;
            if w > 0.0 {
                e[8] = (e[8] * e[3] + m.vel.0 * rate) / w;
                e[9] = (e[9] * e[3] + m.vel.1 * rate) / w;
                // (Their mean speed too, kept here until they are merged.)
                e[11] = (e[11] * e[3] + m.vel.0.hypot(m.vel.1) * rate) / w;
            }
            e[3] = w;
            e[2] = e[2].max(m.r as f32);
        }
        // A crowd milling every which way (cutters waiting round a hauler)
        // has next to no speed taken together, and merged it pushed the
        // smoke nowhere: it went through a smoke field and left it still
        // (Benjamin, 14 Dec: "waiting cutters aren't disturbing smoke. they
        // should cause chaos within a smoke field"). What its bodies' speeds
        // cancel to nothing is given to the air as churn: a push at that
        // speed in a direction that swings round a few times a second, each
        // place on its own, from a spot that wanders in its cell
        // (`swarm_churn` how hard: 0 none).
        let churn_k = crate::tune::screen("swarm_churn", 2.5) as f32;
        for (key, e) in bodies.iter_mut() {
            let mean = e[8].hypot(e[9]);
            let lost = (e[11] * e[11] - mean * mean).max(0.0).sqrt();
            e[11] = 0.0;
            if lost < 1.0 || churn_k <= 0.0 {
                continue;
            }
            let beat = (now * 3.0).floor();
            let seed = dft_sim::noise::hash(key.0 as u64, key.1, beat as i64, 0xC4A0);
            let a = std::f32::consts::TAU * dft_sim::noise::unit(seed) as f32;
            let seed2 = dft_sim::noise::hash(key.0 as u64, key.1, beat as i64, 0xC4A1);
            let (ox, oy) = (dft_sim::noise::unit(seed2) as f32 - 0.5, dft_sim::noise::unit(seed2.rotate_left(17) ^ 0x9E37) as f32 - 0.5);
            e[0] = (key.0 as f32 + 0.5 + 0.7 * ox) * (4.0 * h) as f32;
            e[1] = (key.1 as f32 + 0.5 + 0.7 * oy) * (4.0 * h) as f32;
            // (No push faster than this grid's cells can carry: 40 m/s at
            // most, and under half a cell a step. Unbounded, a fast crowd's
            // came to 250 m/s in 2 m cells and the grid blew up.)
            let most = (0.45 * h / STEP_S).min(40.0) as f32;
            let kick = (churn_k * lost).min(most);
            e[8] += kick * a.cos();
            e[9] += kick * a.sin();
            let sp = e[8].hypot(e[9]);
            if sp > 2.0 * most {
                e[8] *= 2.0 * most / sp;
                e[9] *= 2.0 * most / sp;
            }
            e[3] *= 1.0 + churn_k;
            // (Over the crowd's own breadth: its loops are some 15 m out.)
            e[2] = e[2].max((3.0 * h) as f32).max(18.0);
        }
        let mut bodies: Vec<[f32; 20]> = bodies.into_values().collect();
        bodies.sort_by(|a, b| b[3].total_cmp(&a[3]));
        bodies.truncate(BODIES_MOST);
        mine.extend(bodies);
        let lasting = mine.len();
        // (Sources merged by place the same way, at most SOURCES_MOST.)
        let mut merged: std::collections::HashMap<(i64, i64), [f32; 20]> = std::collections::HashMap::new();
        // (A source smaller than a cell is put in over most of one, so a
        // cutter's wisp is never missed between the cells' middles.)
        for s in sources.iter().filter(|s| owner.get(&((s.at.0 * 8.0) as i64, (s.at.1 * 8.0) as i64)).is_some_and(|&o| o == g.corner_key())) {
            let cell = (2.0 * h).max(s.r);
            let key = (((s.at.0 - g.corner.0) / cell).floor() as i64, ((s.at.1 - g.corner.1) / cell).floor() as i64, (s.r / h).log2().round() as i64);
            let key = (key.0 ^ (key.2 << 32), key.1);
            let e = merged.entry(key).or_insert([(s.at.0 - g.corner.0) as f32, (s.at.1 - g.corner.1) as f32, s.r.max(0.75 * h) as f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
            // (Its age when put in: from the latest blast whose room it is in.)
            let born = claims.iter().filter(|c| c.born.is_some() && s.at.0 >= c.lo.0 && s.at.1 >= c.lo.1 && s.at.0 <= c.hi.0 && s.at.1 <= c.hi.1).filter_map(|c| c.born).fold(f64::MIN, f64::max);
            // (A fire's smoke and its flames (`age0` below 0) come in young, never at the age of a
            // blast whose room they burn in.)
            if born > f64::MIN && s.take != FIRE_TAKE && s.age0 >= 0.0 {
                // (On smoke's clock: busy, early in a blast's life.)
                e[11] = e[11].max(((now - born).max(0.0) * busy_rate()) as f32);
            }
            e[11] = e[11].max(s.age0);
            e[3] += s.dust;
            e[4] += s.soot;
            e[5] += s.steam;
            e[6] = e[6].max(s.heat);
            e[7] = e[7].max(s.take);
            e[8] = 0.5 * (e[8] + s.vel.0);
            e[9] = 0.5 * (e[9] + s.vel.1);
            // (Fuel, and its rate as a mean by fuel.)
            let fw = e[16] + s.fuel;
            if fw > 0.0 {
                e[17] = (e[17] * e[16] + s.burn * s.fuel) / fw;
            }
            e[16] = fw;
        }
        let mut merged: Vec<[f32; 20]> = merged.into_values().collect();
        merged.sort_by(|a, b| (b[3] + b[4] + b[5] + 10.0 * b[16] + b[6] * 1e-4).total_cmp(&(a[3] + a[4] + a[5] + 10.0 * a[16] + a[6] * 1e-4)));
        merged.truncate(SOURCES_MOST);
        // What the ground under each is made of colours its dust and sets
        // how much light it stops; water and ice go up as steam (Benjamin,
        // 12 Dec: "consider where the detonation occurred to color the cloud
        // and alter its opacity").
        {
            let mirror = run.0.mirror.read_recursive();
            for e in merged.iter_mut().filter(|e| e[3] > 0.0) {
                let at = (g.corner.0 + e[0] as f64, g.corner.1 + e[1] as f64);
                match ground_dust(at, &mirror, &body.0) {
                    GroundDust::Steam => {
                        // (Spray and steam, a quarter of the mass rock gives
                        // up: water holds together where loose ground lifts,
                        // and at full mass a front's spray stood along the
                        // whole sea as a white band: 12 Dec, filmed.)
                        e[5] += crate::tune::screen("smoke_water_k", 0.25) as f32 * e[3];
                        e[3] = 0.0;
                    }
                    GroundDust::Dust(c, k, burn) => {
                        e[4] += burn * e[3];
                        e[3] *= 1.0 - burn;
                        // (Snapped to the ramp of ground colours, added to it
                        // while it has room.)
                        let c = match tints.iter().map(|t| ((t[0] - c[0]).powi(2) + (t[1] - c[1]).powi(2) + (t[2] - c[2]).powi(2), *t)).min_by(|a, b| a.0.total_cmp(&b.0)) {
                            Some((d2, t)) if d2 < 0.05f32.powi(2) || tints.len() >= 8 => t,
                            _ => {
                                tints.push(c);
                                c
                            }
                        };
                        e[12] = c[0];
                        e[13] = c[1];
                        e[14] = c[2];
                        e[15] = k;
                    }
                }
            }
        }
        mine.extend(merged);
        // (The lights in the smoke, last: kind 3, for the light pass only.)
        // (A light not the ion's own colour (a fire's) passes through smoke more freely
        // (`fire_smoke_soft`): its glow scatters on through the smoke it lights, so a fire's
        // smoke glows warm well up from its underside, not in a skin a few metres thick.)
        let ion_c = crate::look::ION.at(0.3);
        let soft = crate::tune::screen("fire_smoke_soft", 0.85) as f32;
        for &(a, b, k, r, rgb) in &lights {
            let sf = if rgb == ion_c { 0.0 } else { soft };
            mine.push([(a.0 - g.corner.0) as f32, (a.1 - g.corner.1) as f32, r as f32, k, 0.0, sf, 0.0, 0.0, (b.0 - g.corner.0) as f32, (b.1 - g.corner.1) as f32, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        }
        // The grain's two phases started afresh in turn, each while it is
        // hidden: B at a cycle's start (none of it shown), A half a cycle on
        // (all of B shown); between, the blocks go over from one to the
        // other by the drawing's fixed pattern, never blended.
        let mut flags = 0;
        let age0 = g.age;
        if !steps.is_empty() {
            let a0 = g.age;
            g.age += steps.iter().map(|&d| d as f64).sum::<f64>();
            let cyc = |a: f64, off: f64| ((a + off) / grain_cycle).floor();
            if a0 == 0.0 || cyc(a0, 0.5 * grain_cycle) != cyc(g.age, 0.5 * grain_cycle) {
                flags |= 1;
            }
            if a0 == 0.0 || cyc(a0, 0.0) != cyc(g.age, 0.0) {
                flags |= 2;
            }
        }
        let ph = (g.age / grain_cycle).fract();
        let share_b = 1.0 - (2.0 * ph - 1.0).abs();
        // The box its step works in (Benjamin, 18 Dec: "Optimize it"): the cells round its smoke
        // (its coarse copy's, anything at all) and round what is put in this frame, with
        // `smoke_box_pad` cells to spare, in squares of 64 so every level of the pressure solve
        // lines up; the whole grid while a blast front crosses it, before its first copy is
        // read, or when the box would cover most of it. Grown at once, shrunk a second after
        // it could be. A grid's step cost the same for one wisp as for a sky full of smoke: 4 to
        // 5 ms of the card's time a frame.
        let (region, calm) = {
            let want: [u32; 4] = 'want: {
                if crate::tune::screen("smoke_box", 1.0) < 0.5 || npulse > 0 || !g.remap_from.is_empty() {
                    break 'want [0; 4];
                }
                let maps = MAPS.lock().unwrap_or_else(|e| e.into_inner());
                let n = MAP_N as usize;
                let Some(m) = maps.iter().find(|m| m.0 == g.buffer.id() && m.3.elapsed().as_secs_f64() < 1.0 && m.4.len() >= n * n).map(|m| &m.4) else {
                    if dft_sim::flag!("DFT_SMOKEBOX") && (now.fract() < fleet.step().max(1e-3)) {
                        eprintln!("SMOKEBOX no fresh copy ({} maps)", maps.len());
                    }
                    break 'want [0; 4];
                };
                let thr = crate::tune::screen("smoke_box_ext", 1e-8) as f32;
                let per = (N as usize / n) as f64;
                let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
                for j in 0..n {
                    for i in 0..n {
                        let v = m[j * n + i];
                        if v > thr && v < 1e9 {
                            lo = (lo.0.min(i as f64 * per), lo.1.min(j as f64 * per));
                            hi = (hi.0.max((i + 1) as f64 * per), hi.1.max((j + 1) as f64 * per));
                        }
                    }
                }
                drop(maps);
                for e in &mine[lasting..] {
                    if e[10] > 2.5 {
                        continue;
                    }
                    let (x, y, r) = (e[0] as f64 / h, e[1] as f64 / h, 2.0 * e[2] as f64 / h);
                    lo = (lo.0.min(x - r), lo.1.min(y - r));
                    hi = (hi.0.max(x + r), hi.1.max(y + r));
                }
                if lo.0 > hi.0 {
                    // (Nothing in it at all: the least box, in its middle.)
                    break 'want [N / 2 - 32, N / 2 - 32, 64, 64];
                }
                let pad = crate::tune::screen("smoke_box_pad", 24.0);
                let al = |v: f64, up: bool| -> u32 {
                    let c = if up { (v / 64.0).ceil() } else { (v / 64.0).floor() } * 64.0;
                    c.clamp(0.0, N as f64) as u32
                };
                let (x0, y0, x1, y1) = (al(lo.0 - pad, false), al(lo.1 - pad, false), al(hi.0 + pad, true), al(hi.1 + pad, true));
                if dft_sim::flag!("DFT_SMOKEBOX") && (now.fract() < fleet.step().max(1e-3)) {
                    eprintln!("SMOKEBOX found cells ({:.0}, {:.0})..({:.0}, {:.0}) -> {x0} {y0} {x1} {y1}", lo.0, lo.1, hi.0, hi.1);
                }
                if x1 <= x0 || y1 <= y0 || ((x1 - x0) * (y1 - y0)) as f64 >= 0.85 * (N * N) as f64 {
                    break 'want [0; 4];
                }
                [x0, y0, x1 - x0, y1 - y0]
            };
            if dft_sim::flag!("DFT_SMOKEBOX") && (now.fract() < fleet.step().max(1e-3)) {
                eprintln!("SMOKEBOX t {now:.1} grid {:.1} m wants {:?}; npulse {npulse}, remap {}", h, want, g.remap_from.len());
            }
            let old = g.step_box;
            let within = |a: [u32; 4], b: [u32; 4]| b[2] == 0 || (a[2] > 0 && a[0] >= b[0] && a[1] >= b[1] && a[0] + a[2] <= b[0] + b[2] && a[1] + a[3] <= b[1] + b[3]);
            if want == old {
                g.box_since = None;
            } else if within(want, old) {
                // (Smaller: a second later.)
                let since = *g.box_since.get_or_insert(now);
                if now - since >= 1.0 {
                    g.step_box = want;
                    g.box_since = None;
                }
            } else {
                // (Larger or elsewhere: at once, keeping what it held.)
                g.step_box = if want[2] == 0 || old[2] == 0 {
                    want
                } else {
                    let (x0, y0) = (want[0].min(old[0]), want[1].min(old[1]));
                    let (x1, y1) = ((want[0] + want[2]).max(old[0] + old[2]), (want[1] + want[3]).max(old[1] + old[3]));
                    [x0, y0, x1 - x0, y1 - y0]
                };
                g.box_since = None;
            }
            let calm = g.step_box != g.sent_box || (g.step_box[2] > 0 && g.frames % 120 == 0);
            g.sent_box = g.step_box;
            if dft_sim::flag!("DFT_SMOKEBOX") && calm {
                eprintln!("SMOKEBOX t {now:.1} grid {:.1} m: box {:?} ({:.0}% of the grid)", h, g.step_box, if g.step_box[2] == 0 { 100.0 } else { 100.0 * (g.step_box[2] * g.step_box[3]) as f64 / (N * N) as f64 });
            }
            (g.step_box, calm)
        };
        let cm = (g.corner.0 + 0.5 * span, g.corner.1 + 0.5 * span);
        let pull = dft_sim::bodies::pull(&body.0, cm.0, cm.1);
        frames.push(GridFrame {
            region,
            calm,
            wind: if vacuum() { 0.0 } else { (crate::tune::screen("smoke_wind_mps", 4.0) * crate::tune::spectacle(dft_sim::spectacle::Part::SmokeWind)) as f32 },
            stir: if vacuum() { 0.0 } else { (crate::tune::screen("smoke_stir_mps", 3.0) * crate::tune::spectacle(dft_sim::spectacle::Part::SmokeStir)) as f32 },
            buffer: g.buffer.id(),
            n: N,
            h: h as f32,
            corner: (g.corner.0 as f32, g.corner.1 as f32),
            g: pull.0.hypot(pull.1) as f32,
            steps: steps.clone(),
            time: age0 as f32,
            sources: mine,
            walls,
            flags,
            tune,
            surf_r: body.0.surface_radius(cm.0 / cm.0.hypot(cm.1).max(1.0), cm.1 / cm.0.hypot(cm.1).max(1.0)) as f32,
            sources_lasting: lasting,
            npulse,
            r0: g.r0 as f32,
            // (Sent each frame until the drawing thread says it is done: on
            // a frame its buffer isn't on the card yet, it can't be.)
            remap: g.remap_from.iter().map(|(b, c, h)| (b.id(), (c.0 as f32, c.1 as f32), *h as f32)).collect(),
            life: life as f32,
            front_b,
            edge,
            fines: crate::tune::screen("smoke_fines", 0.35) as f32,
            quiet: {
                let lo = crate::tune::screen("smoke_quiet", 0.35) as f32;
                [lo, lo + 0.15, if g.fine { 1.0 } else { busy_eff as f32 }, if fed && !vacuum() && !g.fine { 1.0 } else { 0.0 }]
            },
            light: {
                let every = crate::tune::screen("smoke_light_every", 1.0).round().max(1.0) as u32;
                g.frames = g.frames.wrapping_add(1);
                (g.frames - 1) % every == 0 || age0 < 0.1
            },
        });
        // Its drawing: the blocks at the screen's grain.
        let shown = g.corner.0 < r && g.corner.0 + span > l && g.corner.1 < t && g.corner.1 + span > b && !dft_sim::flag!("DFT_SMOKENODRAW");
        for e in [g.entity, g.front_entity, g.over_entity] {
            if let Ok(mut v) = q.get_mut(e) {
                let want = if shown { Visibility::Visible } else { Visibility::Hidden };
                if *v != want {
                    *v = want;
                }
            }
        }
        for (k, handle) in [&g.material, &g.front, &g.over].into_iter().enumerate() {
        let Some(mut mat) = materials.get_mut(handle) else { continue };
        {
            let z = match k {
                0 => crate::tune::screen("smoke_z", Z as f64) as f32,
                1 => Z_FRONT,
                _ => Z_OVER,
            };
            mat.d = DrawParams {
                a: Vec4::new((g.corner.0 - view.x) as f32, (g.corner.1 - view.y) as f32, (1.0 / view.mpp) as f32, z),
                b: Vec4::new(h as f32, N as f32, crate::look::grid_m(&view) as f32, opacity),
                c: Vec4::new(g.corner.0 as f32, g.corner.1 as f32, share_b as f32, tune[5]),
                pa: UVec4::new(pal_index[0], pal_index[1], pal_index[2], pal_index[3]),
                pb: UVec4::new(pal_index[4], pal_index[5], pal_index[6], pal_index[7]),
                g: Vec4::new(*dust_mean, crate::tune::screen("smoke_rim_c", 2e-4) as f32, tints.len().min(8) as f32, crate::tune::screen("smoke_colour", 0.12) as f32),
                t: {
                    let mut t = [Vec4::ZERO; 8];
                    for (i, c) in tints.iter().take(8).enumerate() {
                        t[i] = Vec4::new(c[0], c[1], c[2], 1.0);
                    }
                    t
                },
                f: Vec4::new(crate::tune::screen("smoke_depth_k", 1.0) as f32, crate::tune::screen("smoke_depth_max", 2000.0) as f32, crate::tune::screen("smoke_dust_k", 800.0) as f32, k as f32),
                e: Vec4::new(life as f32, fade as f32, g.r0 as f32, body.0.surface_radius(cm.0 / cm.0.hypot(cm.1).max(1.0), cm.1 / cm.0.hypot(cm.1).max(1.0)) as f32),
                h: Vec4::new(crate::tune::screen("smoke_shade_tau", 80.0) as f32, crate::tune::screen("smoke_heat_glow", 1.0) as f32, crate::tune::screen("smoke_lit", 0.8) as f32, crate::tune::screen("smoke_warp", 0.0) as f32),
                lc: {
                    // (The lights in this grid's colour, by their strength; the ion beam's when
                    // none.)
                    // (The strongest light's own colour, never a mean: fire's and the ion's light
                    // averaged to a beige in no palette (the art critic, 18 Dec).)
                    let c = lights.iter().filter(|l| g.contains(l.0, 0.0)).max_by(|a, b| a.2.total_cmp(&b.2)).map(|l| l.4).unwrap_or_else(|| crate::look::ION.at(0.3));
                    // (w: night values' share: `smoke_night` (Benjamin, 21 Dec: "I really like the
                    // night smoke. let's use it if the atmosphere meets a certain alpha threshold
                    // to where it would be more pleasing to watch"), full while the body's air is
                    // drawn clear or faint (the sky dark behind the smoke), easing to today's grey
                    // as it is drawn thicker, from `smoke_night_air_lo` to `smoke_night_air_hi`.)
                    let night = {
                        let air = crate::tiles::air_alpha(&body.0);
                        let (lo, hi) = (crate::tune::screen("smoke_night_air_lo", 0.15), crate::tune::screen("smoke_night_air_hi", 0.35));
                        let k = ((air - lo) / (hi - lo).max(1e-3)).clamp(0.0, 1.0);
                        crate::tune::screen("smoke_night", 1.0).clamp(0.0, 1.0) * (1.0 - k * k * (3.0 - 2.0 * k))
                    };
                    Vec4::new(c[0], c[1], c[2], night as f32)
                },
                k: Vec4::new(crate::tune::screen("fire_sweep", 0.0) as f32, 0.0, 0.0, 0.0),
            };
        }
        }
    }
    // (Added to what waits, never put in its place: the drawing thread runs
    // on its own time, and when two of these landed between two of its
    // turns the first's steps, sources and ground were lost, though the
    // time they stood for had been paid. The code review of 14 Dec. No more
    // than FRAMES_MOST wait: a stalled drawing thread drops the oldest.)
    {
        let mut q = FRAMES.lock().unwrap_or_else(|e| e.into_inner());
        q.extend(frames);
        if q.len() > FRAMES_MOST {
            let cut = q.len() - FRAMES_MOST;
            q.drain(..cut);
        }
    }
}

/// The smoke's work on the processor each frame (DFT_SMOKETIME): its mean
/// and worst over 60 frames.
struct CpuTimer(std::time::Instant);

impl Drop for CpuTimer {
    fn drop(&mut self) {
        if !dft_sim::flag!("DFT_SMOKETIME") {
            return;
        }
        static SUM: Mutex<(u32, f64, f64)> = Mutex::new((0, 0.0, 0.0));
        let ms = self.0.elapsed().as_secs_f64() * 1000.0;
        let mut s = SUM.lock().unwrap_or_else(|e| e.into_inner());
        s.0 += 1;
        s.1 += ms;
        s.2 = s.2.max(ms);
        if s.0 >= 60 {
            eprintln!("SMOKECPU ms a frame: mean {:.3} worst {:.3}", s.1 / s.0 as f64, s.2);
            *s = (0, 0.0, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn room(x: f64, y: f64, w: f64) -> Claim {
        Claim { lo: (x - w, y - w), hi: (x + w, y + w), t: 0.0, born: None, feed_s: 0.0, keep: None, fine: false }
    }

    /// Blasts far apart get a grid each; near ones, or ones whose grids
    /// would overlap, share one.
    #[test]
    fn clusters() {
        assert_eq!(cluster_rooms(&[room(0.0, 0.0, 1000.0), room(50_000.0, 0.0, 1000.0)]).len(), 2);
        assert_eq!(cluster_rooms(&[room(0.0, 0.0, 1000.0), room(1500.0, 0.0, 1000.0)]).len(), 1);
        // (Rooms 1.4 km apart edge to edge: their grids, 1.2 times their
        // size, would overlap, so one.)
        assert_eq!(cluster_rooms(&[room(0.0, 0.0, 1000.0), room(3400.0, 0.0, 1000.0)]).len(), 1);
        // (Three in a row, the middle one joining the two outer ones.)
        assert_eq!(cluster_rooms(&[room(0.0, 0.0, 1000.0), room(50_000.0, 0.0, 1000.0), room(25_000.0, 0.0, 30_000.0)]).len(), 1);
        assert!(cluster_rooms(&[]).is_empty());
        // (Never more than GRIDS_MOST.)
        let many: Vec<Claim> = (0..20).map(|k| room(k as f64 * 100_000.0, 0.0, 1000.0)).collect();
        assert_eq!(cluster_rooms(&many).len(), GRIDS_MOST);
    }
}

/// DFT_GPUDIAG: the card's time for the 2D passes, once a second.
fn print_gpu_diag(store: Res<bevy::diagnostic::DiagnosticsStore>, time: Res<Time>, mut last: Local<f64>) {
    let now = time.elapsed_secs_f64();
    if now - *last < 1.0 {
        return;
    }
    *last = now;
    let mut parts = Vec::new();
    for d in store.iter() {
        let name = d.path().as_str();
        if name.contains("elapsed_gpu") {
            if let Some(v) = d.smoothed() {
                parts.push(format!("{name} {v:.3}"));
            }
        }
    }
    if !parts.is_empty() {
        eprintln!("GPUDIAG ms: {}", parts.join(", "));
    }
}
