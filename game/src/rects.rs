//! Effect blocks (an explosion's fire, smoke and dust; a fissure charge's
//! rings and fire): each an upright rectangle on screen in one colour, put
//! down with `put` while the frame's effects are drawn, and sent to the
//! graphics card as a 16-byte record into a buffer kept from frame to frame
//! (shaders/rects.wgsl makes the corners). As six corners each in a mesh,
//! 168 bytes, made anew every frame, a big blast's tens of thousands of
//! blocks cost the drawing more in moving the mesh about than in working
//! them out (a 100 Mt fissure charge going off: 85 ms frames; 29 Nov).
//! Drawn just over the effects' own mesh (what isn't an upright block: a
//! fireball's core, lines, dots), in the order put down.
use bevy::asset::{uuid_handle, RenderAssetUsages};
use bevy::mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError};
use bevy::render::storage::{ShaderBuffer, ShaderBufferData};
use bevy::shader::{Shader, ShaderRef};
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin, MeshMaterial2d};
use std::cell::RefCell;

pub const RECTS_SHADER: Handle<Shader> = uuid_handle!("8d41f0c2-7a35-4e9b-b1d6-3c58e2a9f017");

/// Drawn at this depth: just over the effects' mesh (drones.rs, 15), as
/// the blocks were drawn after the soft shapes (a fireball's core) there.
const Z: f32 = 15.01;
/// And blocks drawn under the rock in the air (`put_under`): over the
/// ground's tiles (at 0 and below), under the rock a blast throws (air.rs,
/// runs.rs: 9), so the gas in the room under a buried blast's rising dome
/// fills it and shows through its cracks, but not over its rock.
const Z_UNDER: f32 = 8.5;
/// And ground on its way from one cell to another (live.rs): over the
/// ground's pictures and live.rs's squares (4.0), under swaying plants (5),
/// the light (7.9) and the fog (8).
const Z_GROUND: f32 = 4.5;
/// And a blast's gas in the ground's open cells (`put_all_gas`): over the
/// ground's pictures (at 0 and below) and live.rs's squares (4.0), so over
/// the air's haze in a fresh hole (behind them, it showed through it pink),
/// and under ground on its way from cell to cell (4.5), so rock falling
/// through it is drawn over it.
const Z_GAS: f32 = 4.2;
/// And a veil of a blast's gas over the rock in the air (air.rs, 9), under
/// the effects (15): its broken rock in the inferno, not over it.
const Z_VEIL: f32 = 9.5;

/// This frame's blocks of ground on the move (live.rs).
#[derive(Resource, Default)]
pub struct Ground(pub Vec<[u32; 4]>);

pub struct RectsPlugin;

impl Plugin for RectsPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(&RECTS_SHADER, Shader::from_wgsl(include_str!("shaders/rects.wgsl"), "shaders/rects.wgsl")).ok();
        app.add_plugins(Material2dPlugin::<RectMaterial>::default()).add_systems(Startup, setup).add_systems(PostUpdate, send);
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct RectParams {
    a: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct RectMaterial {
    #[uniform(0)]
    p: RectParams,
    #[storage(1, read_only, visibility(vertex))]
    rects: Handle<ShaderBuffer>,
}

impl Material2d for RectMaterial {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(RECTS_SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(RECTS_SHADER)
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

thread_local! {
    /// This frame's blocks so far, on the thread drawing the effects.
    static PUT: RefCell<Vec<[u32; 4]>> = const { RefCell::new(Vec::new()) };
    static PUT_UNDER: RefCell<Vec<[u32; 4]>> = const { RefCell::new(Vec::new()) };
    static PUT_GAS: RefCell<Vec<[u32; 4]>> = const { RefCell::new(Vec::new()) };
    static PUT_VEIL: RefCell<Vec<[u32; 4]>> = const { RefCell::new(Vec::new()) };
}

/// This frame's blocks, as the effects' drawing left them (see `take`).
/// (Over everything, under the rock in the air, and a blast's gas.)
/// And the cutters as slots (drones.rs), in the open and inside the mother
/// swarm, in half pixels (`blocks`), at their own depths (`Z_SLOTS`).
#[derive(Resource, Default)]
pub struct Frame(pub [Vec<[u32; 4]>; 4], pub [Vec<[u32; 4]>; 2]);

/// The cutters as slots: in the open (over the waiting drones, 10.5, under
/// the rock in the air) and inside the mother swarm (behind its near
/// layers). (Their own two meshes, at these depths, until 15 Dec.)
const Z_SLOTS: [f32; 2] = [10.6, crate::swarmview::Z_INSIDE + 0.055];

/// An upright rectangle on screen, pixels from the window's middle (+y up),
/// left, bottom, right and top, in sRGB colour `c` (0 to 1) with alpha.
#[inline]
pub fn put(x0: f32, y0: f32, x1: f32, y1: f32, c: [f32; 4]) {
    let rec = record(x0, y0, x1, y1, c);
    PUT.with(|p| p.borrow_mut().push(rec));
}

/// `put`, under the rock in the air (see `Z_UNDER`).
#[inline]
pub fn put_under(x0: f32, y0: f32, x1: f32, y1: f32, c: [f32; 4]) {
    let rec = record(x0, y0, x1, y1, c);
    PUT_UNDER.with(|p| p.borrow_mut().push(rec));
}

/// Blocks worked out elsewhere, a veil over the rock in the air (see
/// `Z_VEIL`).
pub fn put_all_veil(recs: Vec<[u32; 4]>) {
    PUT_VEIL.with(|p| p.borrow_mut().extend(recs));
}

/// Blocks worked out elsewhere, a blast's gas in open cells (see `Z_GAS`).
pub fn put_all_gas(recs: Vec<[u32; 4]>) {
    PUT_GAS.with(|p| p.borrow_mut().extend(recs));
}

/// Blocks worked out elsewhere (on other threads: see look.rs), put down
/// over everything in the order given.
pub fn put_all(recs: Vec<[u32; 4]>) {
    PUT.with(|p| p.borrow_mut().extend(recs));
}

/// `put_all`, under the rock in the air (see `Z_UNDER`).
pub fn put_all_under(recs: Vec<[u32; 4]>) {
    PUT_UNDER.with(|p| p.borrow_mut().extend(recs));
}

#[inline]
pub fn record(x0: f32, y0: f32, x1: f32, y1: f32, c: [f32; 4]) -> [u32; 4] {
    let px = |v: f32| (v.clamp(-32_000.0, 32_000.0) as i32 as u32) & 0xFFFF;
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    [px(x0) | (px(y0) << 16), px(x1) | (px(y1) << 16), b(c[0]) | (b(c[1]) << 8) | (b(c[2]) << 16) | (b(c[3]) << 24), 0]
}

/// The blocks put down on this thread since the last take (over
/// everything, and under the rock in the air).
pub fn take() -> [Vec<[u32; 4]>; 4] {
    [PUT.with(|p| std::mem::take(&mut *p.borrow_mut())), PUT_UNDER.with(|p| std::mem::take(&mut *p.borrow_mut())), PUT_GAS.with(|p| std::mem::take(&mut *p.borrow_mut())), PUT_VEIL.with(|p| std::mem::take(&mut *p.borrow_mut()))]
}

struct Layer {
    mesh: Handle<Mesh>,
    material: Handle<RectMaterial>,
    buffer: Handle<ShaderBuffer>,
    room: usize,
    z: f32,
    /// Pixels a unit of the records' corners (1, or 0.5 for `half`).
    unit: f32,
}

impl Layer {
    fn new(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<RectMaterial>, buffers: &mut Assets<ShaderBuffer>, z: f32, unit: f32) -> Layer {
        let room = 4096;
        let mesh = meshes.add(corners(room));
        let buffer = buffers.add(ShaderBuffer::with_size((room * 16) as u64, RenderAssetUsages::RENDER_WORLD));
        let material = materials.add(RectMaterial { p: RectParams::default(), rects: buffer.clone() });
        commands.spawn((Mesh2d(mesh.clone()), MeshMaterial2d(material.clone()), Transform::from_xyz(0.0, 0.0, z), bevy::camera::visibility::NoFrustumCulling));
        Layer { mesh, material, buffer, room, z, unit }
    }

    /// The frame's blocks to the card (the buffer grown, with the mesh's
    /// corners, when short).
    fn send(&mut self, list: Vec<[u32; 4]>, meshes: &mut Assets<Mesh>, materials: &mut Assets<RectMaterial>, buffers: &mut Assets<ShaderBuffer>) {
        let n = list.len();
        if n > self.room {
            self.room = (n * 2).next_power_of_two();
            if meshes.insert(&self.mesh, corners(self.room)).is_err() {
                return;
            }
        }
        if n > 0 || materials.get(&self.material).is_some_and(|m| m.p.a.x > 0.0) {
            let size = (self.room * 16) as u64;
            if let Some(mut b) = buffers.get_mut(&self.buffer) {
                b.data = ShaderBufferData::Initialized { data: list.into(), buffer_size: size };
            }
            if let Some(mut m) = materials.get_mut(&self.material) {
                m.p = RectParams { a: Vec4::new(n as f32, self.z, self.unit, 0.0) };
            }
        }
    }
}

/// A layer of blocks at a depth of its own, for a drawing that keeps its
/// own (the mother swarm, swarmview.rs; the far view; the storage drones):
/// its blocks recorded with `blocks` or `record_in` in `unit`s of a pixel
/// (a half for what is snapped to pixels, as an odd-sized window's pixels
/// are on the half-pixel grid; finer for what is not) and sent each frame
/// with `send`.
/// (Its own mesh of six corners a block until 15 Dec: 40,000 blocks, 6.7
/// MB copied and sent each frame, and the drawing thread's preparing grew
/// to 14 ms a frame; the code review of 14 Dec 2026.)
pub struct RectLayer(Layer);

impl RectLayer {
    pub fn new(commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<RectMaterial>, buffers: &mut Assets<ShaderBuffer>, z: f32, unit: f32) -> RectLayer {
        RectLayer(Layer::new(commands, meshes, materials, buffers, z, unit))
    }

    pub fn send(&mut self, list: Vec<[u32; 4]>, meshes: &mut Assets<Mesh>, materials: &mut Assets<RectMaterial>, buffers: &mut Assets<ShaderBuffer>) {
        self.0.send(list, meshes, materials, buffers);
    }
}

/// `record` with its corners in `unit`s of a pixel (for a `RectLayer`), its
/// colour linear (as a mesh's), turned to sRGB bytes here.
#[inline]
pub fn record_in(unit: f32, x0: f32, y0: f32, x1: f32, y1: f32, linear: [f32; 4]) -> [u32; 4] {
    let px = |v: f32| ((v / unit).round().clamp(-32_000.0, 32_000.0) as i32 as u32) & 0xFFFF;
    let a = (linear[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    [px(x0) | (px(y0) << 16), px(x1) | (px(y1) << 16), srgb_byte(linear[0]) | (srgb_byte(linear[1]) << 8) | (srgb_byte(linear[2]) << 16) | (a << 24), 0]
}

/// Six corners a block (two triangles, as drawn into a mesh) to the card's
/// blocks in `unit`s of a pixel (`record_in`): each block's bounds and its
/// first corner's colour, times `tint` (linear: a mesh's material's colour).
pub fn blocks(p: &[[f32; 3]], c: &[[f32; 4]], tint: f32, unit: f32) -> Vec<[u32; 4]> {
    let one = |q: &[[f32; 3]], k: &[[f32; 4]]| {
        let (mut x0, mut y0, mut x1, mut y1) = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for v in q {
            x0 = x0.min(v[0]);
            y0 = y0.min(v[1]);
            x1 = x1.max(v[0]);
            y1 = y1.max(v[1]);
        }
        let k = k[0];
        record_in(unit, x0, y0, x1, y1, [k[0] * tint, k[1] * tint, k[2] * tint, k[3]])
    };
    // (Many: side by side, in order.)
    const APART: usize = 4096;
    if p.len() / 6 > 2 * APART {
        use bevy::tasks::ParallelSlice;
        let n = p.len() / 6;
        let starts: Vec<usize> = (0..n).step_by(APART).collect();
        let parts = starts.par_chunk_map(bevy::tasks::ComputeTaskPool::get(), 1, |_, s| {
            let a = s[0];
            let b = (a + APART).min(n);
            p[a * 6..b * 6].chunks_exact(6).zip(c[a * 6..b * 6].chunks_exact(6)).map(|(q, k)| one(q, k)).collect::<Vec<_>>()
        });
        return parts.concat();
    }
    p.chunks_exact(6).zip(c.chunks_exact(6)).map(|(q, k)| one(q, k)).collect()
}

/// A linear colour's channel as the sRGB byte it rounds to (as the card
/// writes it to the screen), by the 255 linear values where the bytes
/// change, without a power a channel.
#[inline]
pub fn srgb_byte(linear: f32) -> u32 {
    static AT: std::sync::OnceLock<[f32; 255]> = std::sync::OnceLock::new();
    let at = AT.get_or_init(|| {
        std::array::from_fn(|j| {
            let s = (j as f64 + 0.5) / 255.0;
            (if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }) as f32
        })
    });
    at.partition_point(|&t| t <= linear) as u32
}

#[derive(Resource)]
struct Rects([Layer; 5], [Layer; 2]);

/// A mesh of `room` blocks' corners, each only its block's number and which
/// corner it is (see air.rs's `corners`).
fn corners(room: usize) -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    let v: Vec<[f32; 3]> = (0..6 * room.max(1)).map(|i| [(i / 6) as f32, (i % 6) as f32, 0.0]).collect();
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, v);
    m
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<RectMaterial>>, mut buffers: ResMut<Assets<ShaderBuffer>>) {
    let layers = [Z, Z_UNDER, Z_GROUND, Z_GAS, Z_VEIL].map(|z| Layer::new(&mut commands, &mut meshes, &mut materials, &mut buffers, z, 1.0));
    let slots = Z_SLOTS.map(|z| Layer::new(&mut commands, &mut meshes, &mut materials, &mut buffers, z, 0.5));
    commands.insert_resource(Rects(layers, slots));
    commands.insert_resource(Frame::default());
    commands.insert_resource(Ground::default());
}

/// The frame's blocks to the card.
fn send(mut r: ResMut<Rects>, mut frame: ResMut<Frame>, mut ground: ResMut<Ground>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<RectMaterial>>, mut buffers: ResMut<Assets<ShaderBuffer>>) {
    let [a, b, d, e] = std::mem::take(&mut frame.0);
    let lists = [a, b, std::mem::take(&mut ground.0), d, e];
    for (r, list) in r.0.iter_mut().zip(lists) {
        r.send(list, &mut meshes, &mut materials, &mut buffers);
    }
    for (r, list) in r.1.iter_mut().zip(std::mem::take(&mut frame.1)) {
        r.send(list, &mut meshes, &mut materials, &mut buffers);
    }
}
