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
}

/// This frame's blocks, as the effects' drawing left them (see `take`).
/// (Over everything, and under the rock in the air.)
#[derive(Resource, Default)]
pub struct Frame(pub [Vec<[u32; 4]>; 2]);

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
pub fn take() -> [Vec<[u32; 4]>; 2] {
    [PUT.with(|p| std::mem::take(&mut *p.borrow_mut())), PUT_UNDER.with(|p| std::mem::take(&mut *p.borrow_mut()))]
}

struct Layer {
    mesh: Handle<Mesh>,
    material: Handle<RectMaterial>,
    buffer: Handle<ShaderBuffer>,
    room: usize,
    z: f32,
}

#[derive(Resource)]
struct Rects([Layer; 3]);

/// A mesh of `room` blocks' corners, each only its block's number and which
/// corner it is (see air.rs's `corners`).
fn corners(room: usize) -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    let v: Vec<[f32; 3]> = (0..6 * room.max(1)).map(|i| [(i / 6) as f32, (i % 6) as f32, 0.0]).collect();
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, v);
    m
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<RectMaterial>>, mut buffers: ResMut<Assets<ShaderBuffer>>) {
    let mut layer = |z: f32| {
        let room = 4096;
        let mesh = meshes.add(corners(room));
        let buffer = buffers.add(ShaderBuffer::with_size((room * 16) as u64, RenderAssetUsages::RENDER_WORLD));
        let material = materials.add(RectMaterial { p: RectParams::default(), rects: buffer.clone() });
        commands.spawn((Mesh2d(mesh.clone()), MeshMaterial2d(material.clone()), Transform::from_xyz(0.0, 0.0, z), bevy::camera::visibility::NoFrustumCulling));
        Layer { mesh, material, buffer, room, z }
    };
    let layers = [layer(Z), layer(Z_UNDER), layer(Z_GROUND)];
    commands.insert_resource(Rects(layers));
    commands.insert_resource(Frame::default());
    commands.insert_resource(Ground::default());
}

/// The frame's blocks to the card (the buffer grown, with the mesh's
/// corners, when short).
fn send(mut r: ResMut<Rects>, mut frame: ResMut<Frame>, mut ground: ResMut<Ground>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<RectMaterial>>, mut buffers: ResMut<Assets<ShaderBuffer>>) {
    let [a, b] = std::mem::take(&mut frame.0);
    let lists = [a, b, std::mem::take(&mut ground.0)];
    for (r, list) in r.0.iter_mut().zip(lists) {
        let n = list.len();
        if n > r.room {
            r.room = (n * 2).next_power_of_two();
            if meshes.insert(&r.mesh, corners(r.room)).is_err() {
                continue;
            }
        }
        if n > 0 || materials.get(&r.material).is_some_and(|m| m.p.a.x > 0.0) {
            let size = (r.room * 16) as u64;
            if let Some(mut b) = buffers.get_mut(&r.buffer) {
                b.data = ShaderBufferData::Initialized { data: list.into(), buffer_size: size };
            }
            if let Some(mut m) = materials.get_mut(&r.material) {
                m.p = RectParams { a: Vec4::new(n as f32, r.z, 0.0, 0.0) };
            }
        }
    }
}
