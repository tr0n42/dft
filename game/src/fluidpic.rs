//! A fluid's picture on the graphics card (the art critic's challenge at the
//! performance build round, 11 Dec: "draw every frame, with positions moved
//! along the velocity between steps").
//!
//! A fluid paints its blocks once a step, as it did into runs of blocks, but
//! into a picture of one texel a block (`paint`), with its wind at that step
//! beside it (`Wind`). Every frame the card draws the picture with each
//! block moved along the wind by the game time since that step, in whole
//! blocks (shaders/fluidpic.wgsl), so between its steps (30 a second) the
//! smoke flows on at the screen's rate instead of holding still for a frame
//! and jumping. The picture and its wind go to the card only when a new step
//! is painted, not every frame as the runs' records were.
//!
//! Ground in the picture is marked (`GROUND`): never drawn over, never moved
//! from. Drawn just under the effect blocks (rects.rs, 15.01), over the
//! drones' effects mesh (15).
use crate::view::View;
use bevy::asset::{uuid_handle, RenderAssetUsages};
use bevy::mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError, TextureDimension, TextureFormat};
use bevy::shader::{Shader, ShaderRef};
use bevy::sprite_render::{AlphaMode2d, Material2d, Material2dKey, Material2dPipeline, Material2dPlugin, MeshMaterial2d};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

pub const FLUIDPIC_SHADER: Handle<Shader> = uuid_handle!("5f7a2c19-3e84-4b6d-9a0c-71d2e8b4f603");

/// Drawn at this depth: over the drones' effects mesh (15), under the
/// effect blocks (rects.rs, 15.01).
const Z: f32 = 15.005;
/// Never moved along further than this much game time (s): a picture this
/// far behind is shown where it was.
const AGE_MAX: f64 = 0.15;
/// A picture not shown for this long (real frames) is let go.
const UNSEEN_FRAMES: u32 = 120;

/// What a cell function returns for ground: never drawn over (alpha below
/// nothing, so painting it into runs drops it).
pub const GROUND: [f32; 4] = [0.0, 0.0, 0.0, -1.0];

/// A fluid's wind at a step: its grid's corner and cell (m), its size in
/// cells, and each cell's wind (m/s), row by row.
pub struct Wind {
    pub x0: f64,
    pub y0: f64,
    pub h: f64,
    pub nx: usize,
    pub ny: usize,
    pub uv: Vec<[f32; 2]>,
}

impl Wind {
    /// As the card takes it (two floats a cell), worked out where the
    /// picture is painted, off the frame.
    fn bytes(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(self.uv.len() * 8);
        for v in &self.uv {
            data.extend_from_slice(&v[0].to_le_bytes());
            data.extend_from_slice(&v[1].to_le_bytes());
        }
        data
    }
}

/// A step's picture: its lower left block (in blocks of `m` m), its size in
/// blocks, sRGB bytes with alpha a block (row by row from the bottom), the
/// game time of the step, and its wind.
pub struct Picture {
    pub i0: i64,
    pub j0: i64,
    pub w: usize,
    pub h: usize,
    pub m: f64,
    /// (Taken when sent to the card: sent once, never copied on the frame.
    /// Copied, a swarm's frames under a 10 Mt blast spent 2.5 ms on it.)
    pub px: Mutex<Vec<u8>>,
    pub t: f64,
    pub wind: Option<Wind>,
    wind_px: Mutex<Vec<u8>>,
}

/// Paints blocks (i0..=i1, j0..=j1) of `m` m with `cell` (None: nothing;
/// `GROUND`: ground) into a picture for game time `t`, on the pool it is
/// called on.
pub fn paint(i0: i64, i1: i64, j0: i64, j1: i64, m: f64, t: f64, wind: Option<Wind>, cell: &(dyn Fn(i64, i64) -> Option<[f32; 4]> + Sync)) -> Picture {
    use rayon::prelude::*;
    let (w, h) = ((i1 - i0 + 1).max(0) as usize, (j1 - j0 + 1).max(0) as usize);
    let mut px = vec![0u8; w * h * 4];
    let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    px.par_chunks_mut((w * 4).max(1)).enumerate().for_each(|(r, row)| {
        let j = j0 + r as i64;
        for c in 0..w {
            let Some(v) = cell(i0 + c as i64, j) else { continue };
            let o = c * 4;
            if v[3] < 0.0 {
                row[o + 3] = 1;
            } else if v[3] > 0.004 {
                row[o] = b(v[0]);
                row[o + 1] = b(v[1]);
                row[o + 2] = b(v[2]);
                // (Never 1/255: that is ground.)
                row[o + 3] = b(v[3]).max(2);
            }
        }
    });
    let wind_px = Mutex::new(wind.as_ref().map_or(Vec::new(), |w| w.bytes()));
    Picture { i0, j0, w, h, m, px: Mutex::new(px), t, wind, wind_px }
}

/// This frame's pictures to draw: which fluid, its picture, the moment drawn
/// (game s) and how opaque (0 to 1).
static SHOWN: LazyLock<Mutex<Vec<(u64, Arc<Picture>, f64)>>> = LazyLock::new(|| Mutex::new(Vec::new()));

/// Draws fluid `id`'s picture this frame, moved along its wind to game time
/// `now`.
pub fn show(id: u64, pic: &Arc<Picture>, now: f64) {
    SHOWN.lock().unwrap_or_else(|e| e.into_inner()).push((id, pic.clone(), now));
}

pub struct FluidPicPlugin;

impl Plugin for FluidPicPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(&FLUIDPIC_SHADER, Shader::from_wgsl(include_str!("shaders/fluidpic.wgsl"), "shaders/fluidpic.wgsl")).ok();
        app.add_plugins(Material2dPlugin::<PicMaterial>::default()).init_resource::<Pics>().add_systems(Startup, setup).add_systems(PostUpdate, send);
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct PicParams {
    a: Vec4,
    b: Vec4,
    c: Vec4,
    d: Vec4,
    e: Vec4,
    f: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct PicMaterial {
    #[uniform(0)]
    p: PicParams,
    #[texture(1, sample_type = "float", filterable = false)]
    pic: Handle<Image>,
    #[texture(2, sample_type = "float", filterable = false)]
    wind: Handle<Image>,
    #[texture(3, sample_type = "float", filterable = false)]
    prev: Handle<Image>,
}

impl Material2d for PicMaterial {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(FLUIDPIC_SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(FLUIDPIC_SHADER)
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

/// One fluid's picture on screen.
struct Slot {
    entity: Entity,
    material: Handle<PicMaterial>,
    pic: Handle<Image>,
    wind: Handle<Image>,
    /// The picture last sent (to send only a new one), the one before it
    /// (handed over from, block by block: see `HANDOVER_FRAMES`), and
    /// frames since the last arrived.
    sent: Option<Arc<Picture>>,
    prev_img: Handle<Image>,
    prev: Option<Arc<Picture>>,
    since: u32,
    unseen: u32,
}

/// A new step's picture takes over from the last over this many frames, a
/// share of its blocks each (by a fixed pattern keyed to the world's
/// blocks), so the smoke changes on every frame, not only on the frames a
/// step arrives (30 steps a second on a 60 Hz screen: every other frame
/// held; the art and cinematic critics, 11 Dec).
const HANDOVER_FRAMES: f32 = 2.0;

#[derive(Resource, Default)]
struct Pics {
    quad: Handle<Mesh>,
    slots: HashMap<u64, Slot>,
}

fn setup(mut pics: ResMut<Pics>, mut meshes: ResMut<Assets<Mesh>>) {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]);
    pics.quad = meshes.add(m);
}

fn image(w: usize, h: usize, data: Vec<u8>, format: TextureFormat) -> Image {
    Image::new(Extent3d { width: w.max(1) as u32, height: h.max(1) as u32, depth_or_array_layers: 1 }, TextureDimension::D2, data, format, RenderAssetUsages::RENDER_WORLD)
}

fn send(mut commands: Commands, mut pics: ResMut<Pics>, mut images: ResMut<Assets<Image>>, mut materials: ResMut<Assets<PicMaterial>>, view: Res<View>, mut q: Query<&mut Visibility>) {
    let shown = std::mem::take(&mut *SHOWN.lock().unwrap_or_else(|e| e.into_inner()));
    for s in pics.slots.values_mut() {
        s.unseen += 1;
    }
    let quad = pics.quad.clone();
    for (id, pic, now) in shown {
        if pic.w == 0 || pic.h == 0 {
            continue;
        }
        if std::env::var_os("DFT_FLUIDCLOCK").is_some() {
            eprintln!("FLUIDCLOCK {id:x} now {now:.4} pic {:.4}", pic.t);
        }
        if std::env::var_os("DFT_PICDBG").is_some() {
            let px = pic.px.lock().unwrap_or_else(|e| e.into_inner());
            let n = px.chunks(4).filter(|c| c[3] > 1).count();
            let g = px.chunks(4).filter(|c| c[3] == 1).count();
            drop(px);
            let wm = pic.wind.as_ref().map_or(0.0, |w| w.uv.iter().map(|v| v[0].hypot(v[1])).fold(0.0f32, f32::max));
            eprintln!("PICDBG id {id:x} {}x{} m {} at ({}, {}) smoke {n} ground {g} age {:.3} wind max {wm:.0}", pic.w, pic.h, pic.m, pic.i0, pic.j0, now - pic.t);
        }
        let slot = pics.slots.entry(id).or_insert_with(|| {
            let pic_h = images.add(image(1, 1, vec![0; 4], TextureFormat::Rgba8Unorm));
            let wind_h = images.add(image(1, 1, vec![0; 8], TextureFormat::Rg32Float));
            let prev_h = images.add(image(1, 1, vec![0; 4], TextureFormat::Rgba8Unorm));
            let material = materials.add(PicMaterial { p: PicParams::default(), pic: pic_h.clone(), wind: wind_h.clone(), prev: prev_h.clone() });
            let entity = commands.spawn((Mesh2d(quad.clone()), MeshMaterial2d(material.clone()), Transform::from_xyz(0.0, 0.0, Z), bevy::camera::visibility::NoFrustumCulling, Visibility::Visible)).id();
            Slot { entity, material, pic: pic_h, wind: wind_h, sent: None, prev_img: prev_h, prev: None, since: 0, unseen: 0 }
        });
        slot.unseen = 0;
        if let Ok(mut v) = q.get_mut(slot.entity) {
            if *v != Visibility::Visible {
                *v = Visibility::Visible;
            }
        }
        // (A new step's picture and wind to the card; else only where and
        // how far along it is drawn.)
        let new = !slot.sent.as_ref().is_some_and(|s| Arc::ptr_eq(s, &pic));
        if new {
            // (The last picture kept to hand over from: its texture now the
            // one before.)
            std::mem::swap(&mut slot.pic, &mut slot.prev_img);
            slot.prev = slot.sent.take();
            slot.since = 0;
            // (Its pixels taken, not copied; sent again (shown again after
            // being let go), they are gone: drawn empty until the next.)
            let mut px = std::mem::take(&mut *pic.px.lock().unwrap_or_else(|e| e.into_inner()));
            if px.len() != pic.w * pic.h * 4 {
                px = vec![0; pic.w * pic.h * 4];
            }
            let _ = images.insert(&slot.pic, image(pic.w, pic.h, px, TextureFormat::Rgba8Unorm));
            if let Some(w) = &pic.wind {
                let mut data = std::mem::take(&mut *pic.wind_px.lock().unwrap_or_else(|e| e.into_inner()));
                if data.len() != w.nx * w.ny * 8 {
                    data = w.bytes();
                }
                let _ = images.insert(&slot.wind, image(w.nx, w.ny, data, TextureFormat::Rg32Float));
            }
            slot.sent = Some(pic.clone());
        } else {
            slot.since += 1;
        }
        let (cx, cy) = (pic.i0 as f64 * pic.m, pic.j0 as f64 * pic.m);
        let age = (now - pic.t).clamp(0.0, AGE_MAX);
        let (wc, wd) = match &pic.wind {
            Some(w) => (Vec4::new((w.x0 - cx) as f32, (w.y0 - cy) as f32, w.h as f32, 1.0), Vec4::new(w.nx as f32, w.ny as f32, 0.0, 0.0)),
            None => (Vec4::ZERO, Vec4::ZERO),
        };
        // (How far the handover is, and where the last picture lies from
        // this one in blocks: none if its blocks are another size.)
        let (pe, pf) = match &slot.prev {
            Some(q) if q.m == pic.m && q.w > 0 && q.h > 0 => {
                let done = ((slot.since as f32 + 1.0) / HANDOVER_FRAMES).min(1.0);
                (Vec4::new(done, (q.i0 - pic.i0) as f32, (q.j0 - pic.j0) as f32, (now - q.t).clamp(0.0, AGE_MAX + 0.1) as f32), Vec4::new(q.w as f32, q.h as f32, pic.i0.rem_euclid(4096) as f32, pic.j0.rem_euclid(4096) as f32))
            }
            _ => (Vec4::new(1.0, 0.0, 0.0, 0.0), Vec4::new(0.0, 0.0, pic.i0.rem_euclid(4096) as f32, pic.j0.rem_euclid(4096) as f32)),
        };
        let p = PicParams {
            a: Vec4::new((cx - view.x) as f32, (cy - view.y) as f32, (1.0 / view.mpp) as f32, age as f32),
            b: Vec4::new(pic.m as f32, pic.w as f32, pic.h as f32, Z),
            c: wc,
            d: wd,
            e: pe,
            f: pf,
        };
        if let Some(mut mat) = materials.get_mut(&slot.material) {
            mat.p = p;
            if new {
                mat.pic = slot.pic.clone();
                mat.prev = slot.prev_img.clone();
            }
        }
    }
    // Pictures not drawn this frame hidden; long unseen, let go.
    let mut gone = Vec::new();
    for (id, s) in pics.slots.iter() {
        if s.unseen > 0 {
            if let Ok(mut v) = q.get_mut(s.entity) {
                if *v != Visibility::Hidden {
                    *v = Visibility::Hidden;
                }
            }
        }
        if s.unseen > UNSEEN_FRAMES {
            gone.push(*id);
        }
    }
    for id in gone {
        if let Some(s) = pics.slots.remove(&id) {
            commands.entity(s.entity).despawn();
            images.remove(&s.pic);
            images.remove(&s.wind);
            images.remove(&s.prev_img);
            materials.remove(&s.material);
        }
    }
}
