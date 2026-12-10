//! Big falling columns of pouring ground (dft_sim::pour::RunDraw), zoomed
//! out: each column's cells made into squares once, when it starts to fall,
//! into a buffer kept on the graphics card; every tick only a table of how
//! far each column has fallen (16 bytes a column) is sent, and the card
//! moves the squares along (shaders/runs.wgsl). Listed cell by cell every
//! tick, as other rock in the air is (air.rs), a 700,000-cell collapse cost
//! the simulation 30 ms a tick to list and the screen a 30 ms frame every
//! tick to remake and send (30 Nov).
//!
//! Close in (where air.rs cuts cells into textured squares) the columns are
//! drawn by air.rs with the rest, from the same table: few are in sight.
use crate::view::View;
use bevy::asset::{uuid_handle, RenderAssetUsages};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError};
use bevy::render::storage::{ShaderBuffer, ShaderBufferData};
use bevy::shader::{Shader, ShaderRef};
use bevy::sprite_render::{Material2d, Material2dKey, Material2dPipeline, Material2dPlugin, MeshMaterial2d};
use dft_sim::pour::RunDraw;
use std::collections::HashMap;
use std::sync::Arc;

pub const RUNS_SHADER: Handle<Shader> = uuid_handle!("7f1d2c84-3a6e-4b59-9c07-e5a4b8d21f36");

/// A cell's square (shaders/runs.wgsl's Square): x, y from the origin with
/// its column fallen nothing (m), its column's slot, -, -, -, -, colour.
type Square = [f32; 8];
/// A column's slot: its way down (x, y), cells fallen at the last tick and now.
type Slot = [f32; 4];

/// Drawn at this depth (as air.rs).
const Z: f32 = 9.0;
/// A tick (s): moved on at most this far.
const TICK_S: f32 = 0.1;
const AHEAD_MAX: f64 = 0.3;

pub struct RunsPlugin;

impl Plugin for RunsPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(&RUNS_SHADER, Shader::from_wgsl(include_str!("shaders/runs.wgsl"), "shaders/runs.wgsl")).ok();
        app.add_plugins(Material2dPlugin::<RunMaterial>::default()).add_systems(Startup, setup).add_systems(Update, draw);
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct RunParams {
    a: Vec4,
    b: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct RunMaterial {
    #[uniform(0)]
    p: RunParams,
    #[storage(1, read_only, visibility(vertex))]
    squares: Handle<ShaderBuffer>,
    #[storage(2, read_only, visibility(vertex))]
    slots: Handle<ShaderBuffer>,
}

impl Material2d for RunMaterial {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(RUNS_SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(RUNS_SHADER)
    }

    fn specialize(_pipeline: &Material2dPipeline, descriptor: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _key: Material2dKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        let l = layout.0.get_layout(&[crate::air::ATTRIBUTE_WHICH.at_shader_location(0)])?;
        descriptor.vertex.buffers = vec![l];
        Ok(())
    }
}

#[derive(Resource)]
pub(crate) struct Runs {
    mesh: Handle<Mesh>,
    material: Handle<RunMaterial>,
    squares: Handle<ShaderBuffer>,
    slots: Handle<ShaderBuffer>,
    /// Squares the mesh has corners for, and the squares made.
    room: usize,
    count: usize,
    /// The columns in the table (by number: their slot), every slot's entry
    /// and squares, the squares made, and those of columns gone since.
    by_id: HashMap<u64, u32, dft_sim::swarm::Fast>,
    slot: Vec<Slot>,
    slot_len: Vec<usize>,
    held: usize,
    dead: usize,
    /// The table they were made from and when the simulation had it; where
    /// positions are measured from (m); whether drawn here (zoomed out).
    from: Option<Arc<Vec<RunDraw>>>,
    from_t: f64,
    origin: (f64, f64),
    on: bool,
}

impl Runs {
    /// Whether column `id` is drawn here (else air.rs draws it, cell by cell).
    pub(crate) fn holds(&self, id: u64) -> bool {
        self.on && self.by_id.contains_key(&id)
    }
}

/// The table is made anew once columns not in it come to this many cells
/// (and a tenth of those in it): till then air.rs draws them cell by cell.
/// (Every few new columns added, a slump's millions of squares were sent
/// again a few times a second, 50 ms each; 30 Nov.)
const NEW_MIN: usize = 20_000;

fn buffer<T>(n: usize) -> ShaderBuffer {
    ShaderBuffer::with_size((n.max(1) * std::mem::size_of::<T>()) as u64, RenderAssetUsages::RENDER_WORLD)
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<RunMaterial>>, mut buffers: ResMut<Assets<ShaderBuffer>>) {
    let room = 1024;
    let mesh = meshes.add(crate::air::corners(room));
    let squares = buffers.add(buffer::<Square>(room));
    let slots = buffers.add(buffer::<Slot>(64));
    let material = materials.add(RunMaterial { p: RunParams::default(), squares: squares.clone(), slots: slots.clone() });
    commands.spawn((Mesh2d(mesh.clone()), MeshMaterial2d(material.clone()), Transform::from_xyz(0.0, 0.0, Z), bevy::camera::visibility::NoFrustumCulling));
    commands.insert_resource(Runs { mesh, material, squares, slots, room, count: 0, by_id: HashMap::default(), slot: Vec::new(), slot_len: Vec::new(), held: 0, dead: 0, from: None, from_t: 0.0, origin: (0.0, 0.0), on: false });
}

/// Whether the columns are drawn here (zoomed out) rather than by air.rs.
pub fn drawn_whole(view: &View) -> bool {
    1.0 / view.mpp < 2.0
}

pub(crate) fn draw(mut st: ResMut<Runs>, mut meshes: ResMut<Assets<Mesh>>, mut buffers: ResMut<Assets<ShaderBuffer>>, mut materials: ResMut<Assets<RunMaterial>>, view: Res<View>, run: Option<Res<crate::Run>>, fleet: Res<crate::drones::Fleet>, body: Res<crate::Body>, mut perf: ResMut<crate::log::Perf>) {
    let t0 = std::time::Instant::now();
    let Some(run) = run else { return };
    let (runs, runs_t) = {
        let out = run.0.out.lock();
        (out.runs.clone(), out.stats.time)
    };
    let on = drawn_whole(&view);
    let same = st.from.as_ref().is_some_and(|f| Arc::ptr_eq(f, &runs));
    if !on {
        st.on = false;
        st.by_id.clear();
        st.count = 0;
    } else if !same || !st.on {
        // (Made anew: when it comes back on, when the view has gone far
        // from the origin (single precision on the card), when enough
        // columns not in it have come, or when most of it is of columns
        // gone.)
        let far = (view.x - st.origin.0).abs().max((view.y - st.origin.1).abs()) > 20_000.0;
        let new: usize = runs.iter().filter(|r| !st.by_id.contains_key(&r.id)).map(|r| r.cells.len()).sum();
        let remake = !st.on || far || (new >= NEW_MIN && new * 10 >= st.held) || (st.dead > NEW_MIN && st.dead * 2 > st.held) || (runs.is_empty() && st.count > 0);
        st.on = true;
        if remake {
            st.origin = ((view.x / 1024.0).round() * 1024.0, (view.y / 1024.0).round() * 1024.0);
            remake_all(&mut st, &mut meshes, &mut buffers, &body, &runs);
        } else {
            moved(&mut st, &mut buffers, &runs);
        }
        st.from = Some(runs.clone());
        st.from_t = runs_t;
    }
    // (DFT_HIDE=r: left out, to see what draws what.)
    let count = if on && !crate::fx::hidden('r') { st.count } else { 0 };
    let ppm = 1.0 / view.mpp;
    let ahead = (fleet.clock - st.from_t).clamp(-AHEAD_MAX, AHEAD_MAX);
    if let Some(mut m) = materials.get_mut(&st.material) {
        m.p = RunParams {
            a: Vec4::new((st.origin.0 - view.x) as f32, (st.origin.1 - view.y) as f32, ppm as f32, ahead as f32),
            b: Vec4::new(ppm.max(1.0) as f32, Z, count as f32, TICK_S),
        };
    }
    crate::plume::dprof(1, t0);
    perf.add(crate::log::P_DRONES, t0);
}

/// The columns in the table moved on (those gone marked so), and the table
/// of slots sent.
fn moved(st: &mut Runs, buffers: &mut Assets<ShaderBuffer>, runs: &[RunDraw]) {
    let mut seen = vec![false; st.slot.len()];
    for r in runs {
        if let Some(&s) = st.by_id.get(&r.id) {
            seen[s as usize] = true;
            st.slot[s as usize] = slot_of(r);
        }
    }
    for (s, was) in seen.iter().enumerate() {
        if !was && (st.slot[s][0] != 0.0 || st.slot[s][1] != 0.0) {
            st.slot[s] = [0.0; 4];
            st.dead += st.slot_len[s];
        }
    }
    send_slots(st, buffers);
}

fn send_slots(st: &mut Runs, buffers: &mut Assets<ShaderBuffer>) {
    let slots = st.slot.len().max(1).next_power_of_two();
    if let Some(mut b) = buffers.get_mut(&st.slots) {
        let mut data = st.slot.clone();
        data.resize(slots, [0.0; 4]);
        b.data = ShaderBufferData::Initialized { data: data.into(), buffer_size: (slots * std::mem::size_of::<Slot>()) as u64 };
    }
}

/// The table made anew from every column in `runs`: their squares made on
/// all cores and sent.
fn remake_all(st: &mut Runs, meshes: &mut Assets<Mesh>, buffers: &mut Assets<ShaderBuffer>, body: &crate::Body, runs: &[RunDraw]) {
    use rayon::prelude::*;
    let t_new = std::time::Instant::now();
    let p = &body.0;
    st.by_id.clear();
    st.slot.clear();
    st.slot_len.clear();
    st.dead = 0;
    let mut n = 0usize;
    for (i, r) in runs.iter().enumerate() {
        st.by_id.insert(r.id, i as u32);
        st.slot.push(slot_of(r));
        st.slot_len.push(r.cells.len());
        n += r.cells.len();
    }
    st.held = n;
    st.count = n;
    let origin = st.origin;
    let arc = p.radius.max(1.0);
    // (Each cell's colour worked out, not kept: with the ground's radius
    // kept for a metre of arc it is cheap, and putting half a million in a
    // map took 50 ms.)
    let mut sq: Vec<Square> = vec![[0.0; 8]; n];
    {
        // (Cut into each column's share of the squares.)
        let mut parts: Vec<(&RunDraw, usize, &mut [Square])> = Vec::with_capacity(runs.len());
        let mut rest: &mut [Square] = &mut sq;
        for (i, r) in runs.iter().enumerate() {
            let (a, b) = rest.split_at_mut(r.cells.len());
            parts.push((r, i, a));
            rest = b;
        }
        // (Lit by the blasts' light where it starts to fall, as the ground
        // there is: see fx::LightField.)
        let light = crate::fx::LIGHT.lock().unwrap().clone();
        crate::sim::draw_pool().install(|| {
            parts.par_iter_mut().for_each(|(r, i, out)| {
                let s = *i as f32;
                let mut last = ((i64::MIN, i64::MIN), f64::NAN);
                let (bx, by) = (r.base.0 as f64 + 0.5, r.base.1 as f64 + 0.5);
                for (k, &(home, m)) in r.cells.iter().enumerate() {
                    // (The ground's radius kept for the last metre of arc,
                    // as air.rs does.)
                    let (fx, fy) = (home.0 as f64 + 0.5, home.1 as f64 + 0.5);
                    let rr = (fx * fx + fy * fy).sqrt().max(1e-9);
                    let (ux, uy) = (fx / rr, fy / rr);
                    let key = ((ux * arc).round() as i64, (uy * arc).round() as i64);
                    if last.0 != key || last.1.is_nan() {
                        last = (key, p.surface_radius(ux, uy));
                    }
                    let c = dft_sim::render::colour_at(p, m, home.0, home.1, last.1);
                    let c = match &light {
                        Some(l) => l.lit(fx, fy, c),
                        None => c,
                    };
                    // (A column's cell k with it fallen nothing; ground shown
                    // settling, where it lies: see RunDraw.)
                    let (x, y) = if r.settle {
                        ((home.0 as f64 + 0.5 - origin.0) as f32, (home.1 as f64 + 0.5 - origin.1) as f32)
                    } else {
                        ((bx - r.dn.0 as f64 * k as f64 - origin.0) as f32, (by - r.dn.1 as f64 * k as f64 - origin.1) as f32)
                    };
                    out[k] = [x, y, s, 0.0, 0.0, 0.0, 0.0, f32::from_bits(u32::from_le_bytes([c[0], c[1], c[2], 255]))];
                }
            });
        });
    }
    let ta = std::time::Instant::now();
    if n > st.room {
        st.room = (n + n / 2).next_power_of_two();
        if meshes.insert(&st.mesh, crate::air::corners(st.room)).is_err() {
            return;
        }
    }
    let tb = std::time::Instant::now();
    let size = (st.room * std::mem::size_of::<Square>()) as u64;
    if let Some(mut b) = buffers.get_mut(&st.squares) {
        b.data = ShaderBufferData::Initialized { data: sq.into(), buffer_size: size };
    }
    send_slots(st, buffers);
    if std::env::var_os("DFT_RUNS").is_some() {
        eprintln!("runs remade: {} columns, {} cells: made {:.1} ms, mesh {:.1}, sent {:.1}", runs.len(), n, (ta - t_new).as_secs_f64() * 1e3, (tb - ta).as_secs_f64() * 1e3, tb.elapsed().as_secs_f64() * 1e3);
    }
}

/// A column's slot: the way it moves (ground shown settling moves back down
/// to where it lies: the way up, `off` falling to nothing), cells moved at
/// the last tick and now.
fn slot_of(r: &RunDraw) -> Slot {
    let k = if r.settle { -1.0 } else { 1.0 };
    [k * r.dn.0 as f32, k * r.dn.1 as f32, r.prev as f32, r.off as f32]
}
