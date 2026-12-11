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
/// Drawn at this depth: as the fluids before it (fluidpic.rs).
const Z: f32 = 15.005;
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
}

impl Grid {
    fn h(&self) -> f64 {
        LADDER[self.rung]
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
    let sources = std::mem::take(&mut *QUEUE.lock().unwrap_or_else(|e| e.into_inner()));
    if !on() {
        return;
    }
    let Some(run) = run else { return };
    let now = fleet.clock;
    // A grid for each source with none at its rung round it.
    for s in &sources {
        let rung = rung_for(s.size);
        if smoke.grids.iter().any(|g| g.rung == rung && g.contains(s.at, 2.0 * s.r)) {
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
        let entity = commands.spawn((Mesh2d(smoke.quad.clone()), MeshMaterial2d(material.clone()), Transform::from_xyz(0.0, 0.0, Z), bevy::camera::visibility::NoFrustumCulling, Visibility::Visible)).id();
        smoke.grids.push(Grid { rung, corner, buffer, material, entity, walls_job: None, walls_t: f64::NEG_INFINITY, age: 0.0 });
    }
    // Steps owed: whole 1/60 s, at most STEPS_MOST a frame, longer past
    // that up to STEP_LONGEST; further behind, late (and logged).
    smoke.owed += fleet.step();
    let mut steps: Vec<f32> = Vec::new();
    if smoke.owed >= STEP_S {
        let n = (smoke.owed / STEP_S).floor() as usize;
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
    if std::env::var_os("DFT_SMOKEDBG").is_some() && (!sources.is_empty() || (now * 2.0).fract() < 0.02) {
        eprintln!("SMOKEDBG t {now:.2} sources {} grids {} steps {:?} first {:?}", sources.len(), smoke.grids.len(), steps, sources.first());
    }
    let (l, b, r, t) = view.bounds();
    let tune = [
        crate::tune::screen("smoke_curl", 0.25) as f32,
        crate::tune::screen("smoke_buoy", 1.0) as f32,
        crate::tune::screen("smoke_cool_s", 25.0) as f32,
        crate::tune::screen("smoke_settle", 0.6) as f32,
        crate::tune::screen("smoke_light_k", 0.08) as f32,
        crate::tune::screen("smoke_grain_m", 40.0) as f32,
        crate::tune::screen("smoke_expand", 1.0) as f32,
        0.0,
    ];
    let opacity = crate::tune::screen("smoke_opacity", 60.0) as f32;
    let grain_cycle = crate::tune::screen("smoke_grain_s", 6.0);
    let mut frames = Vec::new();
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
        } else if now - g.walls_t > 2.0 || g.walls_t > now {
            g.walls_t = now;
            let job = Arc::new(Mutex::new(None));
            g.walls_job = Some(job.clone());
            let (sh, pl, corner) = (run.0.clone(), body.0.clone(), g.corner);
            crate::sim::job_pool().spawn(move || {
                let mirror = sh.mirror.read();
                let open = |x: f64, y: f64| {
                    let (cx, cy) = (x.floor() as i64, y.floor() as i64);
                    mirror.get(cx, cy).unwrap_or_else(|| pl.base_material(cx, cy)) == dft_sim::materials::VACUUM
                };
                let n = N as usize;
                let mut w = vec![0.0f32; n * n];
                for j in 0..n {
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
        // Its sources, in its own metres from its corner.
        let mine: Vec<[f32; 12]> = sources
            .iter()
            .filter(|s| rung_for(s.size) == g.rung && g.contains(s.at, -2.0 * s.r))
            .map(|s| [(s.at.0 - g.corner.0) as f32, (s.at.1 - g.corner.1) as f32, s.r as f32, s.dust, s.soot, s.steam, s.heat, s.take, s.vel.0, s.vel.1, 0.0, 0.0])
            .collect();
        // The grain's two phases started afresh in turn, each while it is
        // hidden: B at a cycle's start (none of it shown), A half a cycle on
        // (all of B shown); between, the blocks go over from one to the
        // other by the drawing's fixed pattern, never blended.
        let mut flags = 0;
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
            time: g.age as f32,
            sources: mine,
            walls,
            flags,
            tune,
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
                a: Vec4::new((g.corner.0 - view.x) as f32, (g.corner.1 - view.y) as f32, (1.0 / view.mpp) as f32, Z),
                b: Vec4::new(h as f32, N as f32, crate::look::grid_m(&view) as f32, opacity),
                c: Vec4::new(g.corner.0 as f32, g.corner.1 as f32, share_b as f32, tune[5]),
                pa: UVec4::new(pal_index[0], pal_index[1], pal_index[2], pal_index[3]),
                pb: UVec4::new(pal_index[4], pal_index[5], pal_index[6], pal_index[7]),
            };
        }
    }
    *FRAMES.lock().unwrap_or_else(|e| e.into_inner()) = frames;
}
