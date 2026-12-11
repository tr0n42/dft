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
//! The air is held on grids anchored in the world, never on the camera: a
//! grid's cell size is picked from a fixed ladder by the size of what made
//! its smoke (`LADDER`), set once for its life.
//!
//! Stage 1 (behind the tune `smoke_v2`): sources, buoyancy, heat and
//! expansion, the wind carried, eddies kept, pressure by multigrid, smoke
//! carried with its mass kept, dust settling, the carried grain, sky light,
//! and the drawing. Grids at the same rung share all their smoke; grids at
//! different rungs do not yet act on one another (a later stage).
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

pub const STEP_SHADER: Handle<Shader> = uuid_handle!("6b1d0f3e-92a4-4c57-8e1b-3fa0c2d97e14");
pub const DRAW_SHADER: Handle<Shader> = uuid_handle!("0c8e7a52-1f6b-4d39-a2e4-7b95d1c06f28");

/// Cells across a grid.
pub const N: u32 = 512;
/// The cell sizes a grid can have (m).
pub const LADDER: [f64; 5] = [2.0, 8.0, 32.0, 128.0, 512.0];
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
/// Field slots in a grid's buffer (shaders/smoke.wgsl), and the multigrid's
/// levels after them.
pub const SLOTS: u32 = 26;
pub const SLOT_SOLID: u32 = 22;
/// The multigrid's coarsest level (cells across).
pub const MG_COARSEST: u32 = 8;

/// Smoke and heat put in, in world coordinates: within about `r` m of
/// `at`, concentrations added (kg/m³: dust, soot, steam), heat raising the
/// air to at most `heat` K over it, and the air taking `take` of `vel`
/// (m/s). `size` (m): how big what it makes will grow, to pick its grid.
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
}

static QUEUE: Mutex<Vec<Source>> = Mutex::new(Vec::new());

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
/// A grid nothing has been put into for this long (game s) is let go.
const GRID_LIFE_S: f64 = 240.0;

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

/// Whether the smoke module is on (tune `smoke_v2`).
pub fn on() -> bool {
    crate::tune::screen("smoke_v2", 0.0) > 0.5
}

/// A grid: its rung, corner (m, from the body's middle, a whole number of
/// cells), the buffer holding its fields, how it is drawn.
struct Grid {
    rung: usize,
    corner: (f64, f64),
    buffer: Handle<ShaderBuffer>,
    material: Handle<SmokeMaterial>,
    entity: Entity,
    /// The ground's cells as walls: being worked out, and sent.
    walls_job: Option<Arc<Mutex<Option<Vec<f32>>>>>,
    walls_t: f64,
    /// Seconds it has run (its grain's cycle).
    age: f64,
    /// When something was last put into it (game s), and its first
    /// source's radius (its cloud's virtual origin).
    last_fed: f64,
    r0: f64,
}

impl Grid {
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
    pub sources: Vec<[f32; 12]>,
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
}

pub(crate) static FRAMES: Mutex<Vec<GridFrame>> = Mutex::new(Vec::new());

/// The buffer's size for a grid (bytes): its slots and the multigrid's
/// levels (pressure, right side, residual each).
pub(crate) fn buffer_floats() -> u64 {
    let n = N as u64;
    let mut total = SLOTS as u64 * n * n;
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
        }
        app.add_plugins(Material2dPlugin::<SmokeMaterial>::default()).init_resource::<Smoke>().add_systems(Startup, setup).add_systems(PostUpdate, step);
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
    smoke.pal_index = index;
}

/// The rung for smoke that will grow to `size` m: the finest whose grid is
/// at least three times as wide.
fn rung_for(size: f64) -> usize {
    LADDER.iter().position(|&h| N as f64 * h >= 3.0 * size).unwrap_or(LADDER.len() - 1)
}

#[allow(clippy::too_many_arguments)]
fn step(mut commands: Commands, mut smoke: ResMut<Smoke>, fleet: Res<crate::drones::Fleet>, view: Res<View>, run: Option<Res<crate::Run>>, body: Res<crate::Body>, mut buffers: ResMut<Assets<ShaderBuffer>>, mut materials: ResMut<Assets<SmokeMaterial>>, mut q: Query<&mut Visibility>) {
    let mut sources = std::mem::take(&mut *QUEUE.lock().unwrap_or_else(|e| e.into_inner()));
    // (DFT_SMOKETEST=r,height,K: one hot blob of radius r m, `height` m over
    // the ground under the view, at K kelvin over the air, from game second
    // 30 for a second: the core alone, to test.)
    if let Ok(t) = std::env::var("DFT_SMOKETEST") {
        let v: Vec<f64> = t.split(',').filter_map(|x| x.parse().ok()).collect();
        if v.len() == 3 && (30.0..31.0).contains(&fleet.clock) {
            let rr = view.x.hypot(view.y).max(1.0);
            let up = (view.x / rr, view.y / rr);
            let g = body.0.surface_radius(up.0, up.1) + v[1];
            sources.push(Source { at: (up.0 * g, up.1 * g), r: v[0], dust: 0.0, soot: 0.002, steam: 0.0, heat: v[2] as f32, vel: (0.0, 0.0), take: 0.0, size: 10.0 * v[0] });
        }
    }
    let mut movers = std::mem::take(&mut *MOVERS.lock().unwrap_or_else(|e| e.into_inner()));
    if !on() {
        PULSES.lock().unwrap_or_else(|e| e.into_inner()).clear();
        return;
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
            let h = LADDER[1];
            let rate = 0.5 * 1.0 * 4.0 * speed / (h * h * h) * wake * stride as f64;
            movers.push(Mover { at: p1, r: 2.0 * wake.sqrt(), vel: (vel.0 as f32, vel.1 as f32), rate: rate as f32 });
        }
    }
    for (p, r) in &fronts {
        let dp = overpressure(*r, p.tnt_kg);
        // (From 7 kPa, which lifts loose ground, to 300 kPa: inside that the
        // crater's own throw and the fireball have it.)
        if !(7_000.0..300_000.0).contains(&dp) || dtf <= 0.0 {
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
            let k = ((dp / 1e5).min(3.0) * dtf) as f32;
            let v = (0.5 * u).min(50.0);
            sources.push(Source { at: (ux * g, uy * g), r: (0.05 * r).clamp(6.0, 200.0), dust: 0.02 * k, soot: 0.0, steam: 0.0, heat: 0.0, vel: ((tx * v) as f32, (ty * v) as f32), take: 0.15, size: (10.0 * p.tnt_kg.cbrt()).max(400.0) });
        }
    }
    // A grid for each source no grid covers yet. (Smoke goes into whatever
    // grid already covers its place, the finest first, so all of a blast's
    // smoke is one air: grids of different cells don't yet act on one
    // another, and a blast's dust, fireball and pours in three grids each
    // went their own way.)
    for s in &sources {
        let rung = rung_for(s.size);
        if smoke.grids.iter().any(|g| g.contains(s.at, s.r)) {
            continue;
        }
        let h = LADDER[rung];
        let span = N as f64 * h;
        // (Round its first smoke, raised so most of it is sky: smoke goes up.)
        let rr = s.at.0.hypot(s.at.1).max(1.0);
        let up = (s.at.0 / rr, s.at.1 / rr);
        let mid = (s.at.0 + up.0 * 0.3 * span, s.at.1 + up.1 * 0.3 * span);
        let brick = 32.0 * h;
        let corner = (((mid.0 - 0.5 * span) / brick).floor() * brick, ((mid.1 - 0.5 * span) / brick).floor() * brick);
        let buffer = buffers.add(ShaderBuffer::with_size(buffer_floats() * 4, RenderAssetUsages::RENDER_WORLD));
        let pal = smoke.palettes.clone();
        let material = materials.add(SmokeMaterial { d: DrawParams::default(), fields: buffer.clone(), pal });
        let entity = commands.spawn((Mesh2d(smoke.quad.clone()), MeshMaterial2d(material.clone()), Transform::from_xyz(0.0, 0.0, crate::tune::screen("smoke_z", Z as f64) as f32), bevy::camera::visibility::NoFrustumCulling, Visibility::Visible)).id();
        smoke.grids.push(Grid { rung, corner, buffer, material, entity, walls_job: None, walls_t: f64::NEG_INFINITY, age: 0.0, last_fed: now, r0: s.r });
    }
    // Steps owed: whole 1/60 s, at most STEPS_MOST a frame, longer past
    // that up to STEP_LONGEST; further behind, late (and logged).
    smoke.owed += fleet.step();
    let mut steps: Vec<f32> = Vec::new();
    if smoke.owed >= STEP_S - 1e-9 {
        let n = ((smoke.owed + 1e-9) / STEP_S).floor() as usize;
        if n <= STEPS_MOST {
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
        crate::fluid::note_reset(0);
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
    if std::env::var_os("DFT_SMOKEDBG").is_some() && (!sources.is_empty() || (now * 2.0).fract() < 0.02) {
        eprintln!("SMOKEDBG t {now:.2} sources {} grids {} steps {:?} first {:?}", sources.len(), smoke.grids.len(), steps, sources.first());
    }
    let (l, b, r, t) = view.bounds();
    let gk = {
        let p = dft_sim::bodies::pull(&body.0, view.x, view.y);
        p.0.hypot(p.1) / 9.81
    };
    let tune = [
        crate::tune::screen("smoke_curl", 0.25) as f32,
        crate::tune::screen("smoke_buoy", 1.0) as f32,
        crate::tune::screen("smoke_cool_s", 3.0) as f32,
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
    // Grids nothing has been put into for GRID_LIFE_S let go (their smoke
    // long thinned; kept, every grid ever made stepped every frame and held
    // 33 MB: the performance critic, 11 Dec).
    let life = GRID_LIFE_S * crate::tune::spectacle(dft_sim::spectacle::Part::SmokeLife);
    let mut gone = Vec::new();
    smoke.grids.retain(|g| {
        let keep = now - g.last_fed < life && now >= g.last_fed - 1.0;
        if !keep {
            gone.push((g.entity, g.buffer.clone(), g.material.clone()));
        }
        keep
    });
    for (e, b, m) in gone {
        commands.entity(e).despawn();
        buffers.remove(&b);
        materials.remove(&m);
    }
    let Smoke { grids, pal_index, .. } = &mut *smoke;
    for g in grids.iter_mut() {
        let h = g.h();
        let span = N as f64 * h;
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
                        w[j * n + i] = if solid >= 3 { 1.0 } else { 0.0 };
                    }
                }
                *job.lock().unwrap_or_else(|e| e.into_inner()) = Some(w);
            });
        }
        // What acts on it, in its own metres from its corner: first what acts
        // on every step (blast fronts reaching it, bodies in it), then the
        // sources, put in once.
        let mut mine: Vec<[f32; 12]> = Vec::new();
        for (p, r) in &fronts {
            let d = (p.at.0 - (g.corner.0 + 0.5 * span)).hypot(p.at.1 - (g.corner.1 + 0.5 * span));
            if d - r > 0.75 * span {
                continue;
            }
            let (u, front) = behind_front(overpressure(*r, p.tnt_kg));
            let l = C0 * positive_s(*r, p.tnt_kg);
            mine.push([(p.at.0 - g.corner.0) as f32, (p.at.1 - g.corner.1) as f32, *r as f32, u as f32 * shove, l as f32, front as f32, g.age as f32, curl, 0.0, 0.0, 1.0, 0.0]);
        }
        let npulse = mine.len();
        // (Bodies merged by place, cells four across, at most BODIES_MOST a
        // grid; every cell's step looks at each, and an ion beam's chunks
        // and a swarm sent thousands: frames of 250 ms.)
        let mut bodies: std::collections::HashMap<(i64, i64), [f32; 12]> = std::collections::HashMap::new();
        for m in &movers {
            if !g.contains(m.at, 0.0) {
                continue;
            }
            let key = (((m.at.0 - g.corner.0) / (4.0 * h)).floor() as i64, ((m.at.1 - g.corner.1) / (4.0 * h)).floor() as i64);
            let e = bodies.entry(key).or_insert([(m.at.0 - g.corner.0) as f32, (m.at.1 - g.corner.1) as f32, (2.0 * h) as f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0]);
            // (Callers give the rate for an 8 m cell's air; this grid's cells
            // hold (h/8)³ as much: the accuracy critic, 11 Dec.)
            let rate = m.rate * (LADDER[1] / h).powi(3) as f32;
            let w = e[3] + rate;
            if w > 0.0 {
                e[8] = (e[8] * e[3] + m.vel.0 * rate) / w;
                e[9] = (e[9] * e[3] + m.vel.1 * rate) / w;
            }
            e[3] = w;
            e[2] = e[2].max(m.r as f32);
        }
        let mut bodies: Vec<[f32; 12]> = bodies.into_values().collect();
        bodies.sort_by(|a, b| b[3].total_cmp(&a[3]));
        bodies.truncate(BODIES_MOST);
        mine.extend(bodies);
        let lasting = mine.len();
        // (Sources merged by place the same way, at most SOURCES_MOST.)
        let mut merged: std::collections::HashMap<(i64, i64), [f32; 12]> = std::collections::HashMap::new();
        for s in sources.iter().filter(|s| owner.get(&((s.at.0 * 8.0) as i64, (s.at.1 * 8.0) as i64)).is_some_and(|&o| o == g.corner_key())) {
            let cell = (2.0 * h).max(s.r);
            let key = (((s.at.0 - g.corner.0) / cell).floor() as i64, ((s.at.1 - g.corner.1) / cell).floor() as i64, (s.r / h).log2().round() as i64);
            let key = (key.0 ^ (key.2 << 32), key.1);
            let e = merged.entry(key).or_insert([(s.at.0 - g.corner.0) as f32, (s.at.1 - g.corner.1) as f32, s.r as f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
            e[3] += s.dust;
            e[4] += s.soot;
            e[5] += s.steam;
            e[6] = e[6].max(s.heat);
            e[7] = e[7].max(s.take);
            e[8] = 0.5 * (e[8] + s.vel.0);
            e[9] = 0.5 * (e[9] + s.vel.1);
        }
        let mut merged: Vec<[f32; 12]> = merged.into_values().collect();
        merged.sort_by(|a, b| (b[3] + b[4] + b[5] + b[6] * 1e-4).total_cmp(&(a[3] + a[4] + a[5] + a[6] * 1e-4)));
        merged.truncate(SOURCES_MOST);
        mine.extend(merged);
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
        let cm = (g.corner.0 + 0.5 * span, g.corner.1 + 0.5 * span);
        let pull = dft_sim::bodies::pull(&body.0, cm.0, cm.1);
        frames.push(GridFrame {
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
        });
        // Its drawing: the blocks at the screen's grain.
        let shown = g.corner.0 < r && g.corner.0 + span > l && g.corner.1 < t && g.corner.1 + span > b;
        if let Ok(mut v) = q.get_mut(g.entity) {
            let want = if shown { Visibility::Visible } else { Visibility::Hidden };
            if *v != want {
                *v = want;
            }
        }
        if let Some(mut mat) = materials.get_mut(&g.material) {
            mat.d = DrawParams {
                a: Vec4::new((g.corner.0 - view.x) as f32, (g.corner.1 - view.y) as f32, (1.0 / view.mpp) as f32, crate::tune::screen("smoke_z", Z as f64) as f32),
                b: Vec4::new(h as f32, N as f32, crate::look::grid_m(&view) as f32, opacity),
                c: Vec4::new(g.corner.0 as f32, g.corner.1 as f32, share_b as f32, tune[5]),
                pa: UVec4::new(pal_index[0], pal_index[1], pal_index[2], pal_index[3]),
                pb: UVec4::new(pal_index[4], pal_index[5], pal_index[6], pal_index[7]),
            };
        }
    }
    *FRAMES.lock().unwrap_or_else(|e| e.into_inner()) = frames;
}
