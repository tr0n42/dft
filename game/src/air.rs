//! Rock in the air (chunks cut free, a blast's dome, drops): each cell drawn
//! as the tiles draw ground (the colour and texture of the place it was cut
//! from, bevelled where open), placed smoothly and turned with its body, so
//! it looks the same falling as standing and settled.
//!
//! The list of squares (one 32-byte record each: where, its turn, speed,
//! spin, colour, which square of its cell) is made only when the simulation
//! has moved on (ten times a game second at 1x) and sent to the graphics
//! card into a buffer kept from one list to the next; the card makes each
//! square's corners and moves it on to the moment drawn by its own speed
//! and turn (shaders/air.wgsl). Made on the processor every frame, as
//! before, a 100 Mt blast's dome of some 215,000 cells was 36 MB of corners
//! sent every frame, and the game dropped to 43 frames a second while it
//! flew; sent as corners ten times a second, 41 MB each, frames of 50 to 80
//! ms (28 Nov).
use crate::view::View;
use bevy::asset::{uuid_handle, RenderAssetUsages};
use bevy::mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError};
use bevy::render::storage::{ShaderBuffer, ShaderBufferData};
use bevy::shader::{Shader, ShaderRef};
use bevy::sprite_render::{Material2d, Material2dKey, Material2dPipeline, Material2dPlugin, MeshMaterial2d};
use dft_sim::bodies::AirCell;
use dft_sim::materials::MatId;
use std::collections::HashMap;
use std::sync::Arc;

pub const AIR_SHADER: Handle<Shader> = uuid_handle!("2c9e4a71-5b3d-4f08-8e6a-0d7b1c3f9a55");

/// A square as the graphics card reads it (shaders/air.wgsl's Square): x,
/// y from the origin (m), turn (rad), which square of its cell; speed x, y
/// (m/s), spin (rad/s), colour (sRGB bytes, as the float's bits).
type Square = [f32; 8];

/// A tick of the simulation (s): pouring ground is moved on at most this far.
const TICK_S: f32 = 0.1;
/// Drawn at this depth: under the drones, over the ground.
const Z: f32 = 9.0;
/// Never moved on more than this many game seconds either way, should the
/// clocks part.
const AHEAD_MAX: f64 = 0.3;
/// Close in, the squares each cell is cut into across: as many as fit (as on
/// the tiles), at most this many, fewer when many cells are on screen.
const TEXELS_MAX: usize = 8;
/// Most cells' colours worked out anew for one list (see `make`).
const COLOURS_NEW: usize = 150_000;
/// At most this many texel squares in all.
const TEXEL_SQUARES: usize = 150_000;

/// The view's left and right with a quarter of its width either side.
fn rect_l(l: f64, r: f64) -> f64 {
    l - 0.25 * (r - l)
}

fn rect_r(l: f64, r: f64) -> f64 {
    r + 0.25 * (r - l)
}

pub struct AirPlugin;

impl Plugin for AirPlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Assets<Shader>>().insert(&AIR_SHADER, Shader::from_wgsl(include_str!("shaders/air.wgsl"), "shaders/air.wgsl")).ok();
        app.add_plugins(Material2dPlugin::<AirMaterial>::default()).add_systems(Startup, setup).add_systems(Update, draw.after(crate::runs::draw));
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct AirParams {
    a: Vec4,
    b: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct AirMaterial {
    #[uniform(0)]
    p: AirParams,
    #[storage(1, read_only, visibility(vertex))]
    squares: Handle<ShaderBuffer>,
}

impl Material2d for AirMaterial {
    fn vertex_shader() -> ShaderRef {
        ShaderRef::Handle(AIR_SHADER)
    }

    fn fragment_shader() -> ShaderRef {
        ShaderRef::Handle(AIR_SHADER)
    }

    fn specialize(_pipeline: &Material2dPipeline, descriptor: &mut RenderPipelineDescriptor, layout: &MeshVertexBufferLayoutRef, _key: Material2dKey<Self>) -> Result<(), SpecializedMeshPipelineError> {
        let l = layout.0.get_layout(&[ATTRIBUTE_WHICH.at_shader_location(0)])?;
        descriptor.vertex.buffers = vec![l];
        Ok(())
    }
}

/// The mesh and material, and what the lists were made from.
#[derive(Resource)]
struct Air {
    mesh: Handle<Mesh>,
    material: Handle<AirMaterial>,
    squares: Handle<ShaderBuffer>,
    /// Squares the buffer and the mesh (six corners each, only counted:
    /// the card makes them) have room for, and how many are listed.
    room: usize,
    count: usize,
    /// The cells they were made from (the simulation's own list, kept to
    /// see when it sends a new one), and when it had them there.
    from: Option<Arc<Vec<AirCell>>>,
    from_runs: Option<Arc<Vec<dft_sim::pour::RunDraw>>>,
    /// Cells of columns runs.rs hadn't taken yet, in the last list.
    extra: usize,
    from_t: f64,
    /// Where the lists' positions are measured from (m).
    origin: (f64, f64),
    /// Squares a cell across, and (close in, where only cells in sight are
    /// listed) the rectangle listed (m).
    texels: usize,
    listed: Option<(f64, f64, f64, f64)>,
    /// The texture kind of each material, and each cell's colour where it
    /// was cut from (two generations: when the newer is full, the older is
    /// dropped, and colours still in use come back from it).
    kinds: Vec<dft_sim::texture::Kind>,
    colour: HashMap<((i64, i64), MatId), [u8; 3], dft_sim::swarm::Fast>,
    old_colour: HashMap<((i64, i64), MatId), [u8; 3], dft_sim::swarm::Fast>,
}

/// A mesh of `room` squares' corners, each only its square's number and
/// which corner it is: the card makes them from the squares' buffer. (Not
/// by the corner's own number as drawn: meshes share the card's buffers, so
/// that doesn't start at nothing.)
pub(crate) fn corners(room: usize) -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    // (One 32-bit number a corner, square x 8 + corner: as three floats a
    // corner, a collapse's million squares were 75 MB of mesh to make and
    // send at once, a frame of 160 ms; 30 Nov.)
    let v: Vec<u32> = (0..6 * room.max(1) as u32).map(|i| (i / 6) * 8 + i % 6).collect();
    m.insert_attribute(ATTRIBUTE_WHICH, v);
    m
}

/// A corner's square and which corner it is (square x 8 + corner).
pub(crate) const ATTRIBUTE_WHICH: bevy::mesh::MeshVertexAttribute = bevy::mesh::MeshVertexAttribute::new("DftWhich", 0x7d1f_0a33, bevy::render::render_resource::VertexFormat::Uint32);

fn buffer(room: usize) -> ShaderBuffer {
    ShaderBuffer::with_size((room.max(1) * std::mem::size_of::<Square>()) as u64, RenderAssetUsages::RENDER_WORLD)
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<AirMaterial>>, mut buffers: ResMut<Assets<ShaderBuffer>>) {
    let room = 1024;
    let mesh = meshes.add(corners(room));
    let squares = buffers.add(buffer(room));
    let material = materials.add(AirMaterial { p: AirParams::default(), squares: squares.clone() });
    commands.spawn((Mesh2d(mesh.clone()), MeshMaterial2d(material.clone()), Transform::from_xyz(0.0, 0.0, Z), bevy::camera::visibility::NoFrustumCulling));
    commands.insert_resource(Air { mesh, material, squares, room, count: 0, from: None, from_runs: None, extra: 0, from_t: 0.0, origin: (0.0, 0.0), texels: 1, listed: None, kinds: Vec::new(), colour: HashMap::default(), old_colour: HashMap::default() });
}

/// Every frame: the lists made again if the simulation sent new cells (or,
/// close in, the view moved off what was listed or wants another number of
/// texels); the moment drawn and the view handed to the graphics card.
fn draw(mut air: ResMut<Air>, mut meshes: ResMut<Assets<Mesh>>, mut buffers: ResMut<Assets<ShaderBuffer>>, mut materials: ResMut<Assets<AirMaterial>>, view: Res<View>, run: Option<Res<crate::Run>>, fleet: Res<crate::drones::Fleet>, body: Res<crate::Body>, held: Res<crate::runs::Runs>, mut perf: ResMut<crate::log::Perf>) {
    let t0 = std::time::Instant::now();
    let Some(run) = run else { return };
    let (cells, runs, cells_t) = {
        let out = run.0.out.lock();
        (out.chunks.clone(), out.runs.clone(), out.stats.time)
    };
    let now = fleet.clock;
    let ppm = 1.0 / view.mpp;
    let (l, b, r, t) = view.bounds();
    let ahead = (now - cells_t).clamp(-AHEAD_MAX, AHEAD_MAX);
    // (Past today's look, thrown rock trails dust into the dust fluid along
    // its way (the lever's `debris_trails`: none at or below today's): a
    // fixed one in eight of what flies fast in or near the view, so its
    // stream comes out sideways and every which way as the rock does. The
    // cinematic critic, 11 Dec.)
    let trails = (crate::tune::unreal(dft_sim::spectacle::Part::DebrisTrails) - 1.0).max(0.0);
    let dt = fleet.step().min(0.1);
    if trails > 0.0 && dt > 0.0 {
        let mut n = 0;
        for a in cells.iter() {
            if n >= 400 {
                break;
            }
            let (x, y) = (a.x + a.vx as f64 * ahead, a.y + a.vy as f64 * ahead);
            if x < rect_l(l, r) || x > rect_r(l, r) || y < b - 0.25 * (t - b) || y > t + 0.25 * (t - b) {
                continue;
            }
            if a.vx.hypot(a.vy) < 15.0 || (a.home.0 ^ a.home.1.rotate_left(7)) & 7 != 0 {
                continue;
            }
            n += 1;
            crate::smoke::pour_amount(x, y, 0.0, 2.0, (2.0 * a.size.max(1) as f32).max(2.0), (2.5 * trails * dt) as f32);
        }
    }
    // Thrown rock as bodies through the smoke (its module's stage 4): a
    // fixed one in four of what flies fast near the view, each dragging the
    // air at its drag ½ρC_dAv² over its cell's air (C_d 1, its own side).
    if dt > 0.0 {
        let wake = crate::tune::spectacle(dft_sim::spectacle::Part::MoverWake);
        let mut n = 0;
        for a in cells.iter() {
            if n >= 1000 {
                break;
            }
            let speed = a.vx.hypot(a.vy) as f64;
            if speed < 10.0 || (a.home.0 ^ a.home.1.rotate_left(5)) & 3 != 0 {
                continue;
            }
            let (x, y) = (a.x + a.vx as f64 * ahead, a.y + a.vy as f64 * ahead);
            if x < rect_l(l, r) || x > rect_r(l, r) || y < b - 0.25 * (t - b) || y > t + 0.25 * (t - b) {
                continue;
            }
            n += 1;
            let side = a.size.max(1) as f64;
            let rate = 0.5 * side * side * speed / 512.0 * wake * 4.0;
            crate::smoke::mover(crate::smoke::Mover { at: (x, y), r: side.max(2.0), vel: (a.vx, a.vy), rate: rate as f32 });
        }
    }
    // Close in, how finely each is drawn needs how many are in sight.
    let mut texels = 1;
    let mut in_sight: Vec<&AirCell> = Vec::new();
    // (Listed with a margin, so a pan doesn't need them listed again at once.)
    let (mw, mh) = (0.25 * (r - l), 0.25 * (t - b));
    let rect = (l - mw, b - mh, r + mw, t + mh);
    // Close in, the big falling columns (zoomed out, runs.rs draws them)
    // are listed here with the rest, those in sight cell by cell.
    let mut extra: Vec<AirCell> = Vec::new();
    if ppm >= 2.0 {
        let inside = |a: &AirCell| {
            let (x, y) = (a.x + a.vx as f64 * ahead, a.y + a.vy as f64 * ahead);
            x > rect.0 - 2.0 && x < rect.2 + 2.0 && y > rect.1 - 2.0 && y < rect.3 + 2.0
        };
        let tick = TICK_S as f64;
        for r in runs.iter() {
            let (dx, dy) = (r.dn.0 as f64, r.dn.1 as f64);
            let (bx, by) = (r.base.0 as f64 + 0.5, r.base.1 as f64 + 0.5);
            let n = r.cells.len() as f64;
            // (Its two ends, now and at the last tick: wholly out of the
            // listed rectangle, none of it is looked at.)
            let ends = [r.prev, r.off, r.prev - n, r.off - n].map(|d| (bx + dx * d, by + dy * d));
            let (x0, x1) = ends.iter().fold((f64::MAX, f64::MIN), |a, e| (a.0.min(e.0), a.1.max(e.0)));
            let (y0, y1) = ends.iter().fold((f64::MAX, f64::MIN), |a, e| (a.0.min(e.1), a.1.max(e.1)));
            if !r.settle && (x1 < rect.0 - 2.0 || x0 > rect.2 + 2.0 || y1 < rect.1 - 2.0 || y0 > rect.3 + 2.0) {
                continue;
            }
            // (Ground shown settling moves back down to where it lies.)
            let (sx, sy) = if r.settle { (-dx, -dy) } else { (dx, dy) };
            let (vx, vy) = ((sx * (r.off - r.prev) / tick) as f32, (sy * (r.off - r.prev) / tick) as f32);
            for (k, &(home, m)) in r.cells.iter().enumerate() {
                let (px, py) = if r.settle { (home.0 as f64 + 0.5 - dx * r.prev, home.1 as f64 + 0.5 - dy * r.prev) } else { (bx + dx * (r.prev - k as f64), by + dy * (r.prev - k as f64)) };
                let a = AirCell { x: px, y: py, angle: 0.0, home, m, vx, vy, spin: 0.0, between: true, size: 1 };
                if inside(&a) {
                    extra.push(a);
                }
            }
        }
        in_sight = cells.iter().filter(|a| inside(a)).chain(extra.iter()).collect();
    } else {
        // Zoomed out, the columns runs.rs hasn't taken into its table yet
        // (a few, small) are drawn here cell by cell.
        for r in runs.iter().filter(|r| !held.holds(r.id)) {
            push_run(r, &mut extra);
        }
    }
    // (Close in, each cell cut into as many squares as fit, with its ground's grain and bevels,
    // so a chunk cut free looks as it did in the ground. This sat in the zoomed-out branch above,
    // where it could never pass, so every cell in the air was one flat square at any zoom:
    // Benjamin, 29 Dec, "This is very evident on smaller bodies where a chunk flies off and loses
    // all its shading".)
    while texels < TEXELS_MAX && (texels * 2) as f64 <= ppm && in_sight.len() * (texels * 2) * (texels * 2) <= TEXEL_SQUARES {
        texels *= 2;
    }
    let same_cells = air.from.as_ref().is_some_and(|f| Arc::ptr_eq(f, &cells)) && ((ppm < 2.0 && extra.is_empty() && air.extra == 0) || air.from_runs.as_ref().is_some_and(|f| Arc::ptr_eq(f, &runs)));
    let view_ok = match (texels, air.listed) {
        (1, _) => true,
        (_, Some((x0, y0, x1, y1))) => l >= x0 && r <= x1 && b >= y0 && t <= y1,
        _ => false,
    };
    if !same_cells || texels != air.texels || !view_ok {
        let list: Vec<&AirCell> = if texels == 1 { cells.iter().chain(extra.iter()).collect() } else { in_sight };
        air.extra = if texels == 1 { extra.len() } else { 0 };
        make(&mut air, &mut meshes, &mut buffers, &body, &list, texels, (view.x, view.y));
        air.from = Some(cells.clone());
        air.from_runs = Some(runs.clone());
        air.from_t = cells_t;
        air.texels = texels;
        air.listed = if texels == 1 { None } else { Some(rect) };
    }
    let ahead = (now - air.from_t).clamp(-AHEAD_MAX, AHEAD_MAX);
    if let Some(mut m) = materials.get_mut(&air.material) {
        m.p = AirParams {
            a: Vec4::new((air.origin.0 - view.x) as f32, (air.origin.1 - view.y) as f32, ppm as f32, ahead as f32),
            b: Vec4::new(ppm.max(1.0) as f32, Z, air.count as f32, TICK_S),
        };
    }
    perf.add(crate::log::P_DRONES, t0);
}

/// The squares listed from `list`, each cell `texels` squares across, on
/// all cores, and sent to the card (into the buffer it has, grown if need
/// be, with the mesh's count of corners).
fn make(air: &mut Air, meshes: &mut Assets<Mesh>, buffers: &mut Assets<ShaderBuffer>, body: &crate::Body, list: &[&AirCell], texels: usize, origin: (f64, f64)) {
    // (DFT_HIDE=a: the rock in the air left out, to see what draws what.)
    let list: &[&AirCell] = if crate::fx::hidden('a') { &[] } else { list };
    use dft_sim::texture::{self as tx, Sides};
    use rayon::prelude::*;
    let p = &body.0;
    if air.kinds.is_empty() {
        air.kinds = tx::kinds(&p.mats);
    }
    if air.colour.len() > 3_000_000 {
        air.old_colour = std::mem::take(&mut air.colour);
    }
    // (Measured from a round point near the view, so the card's single
    // precision stays fine.)
    let origin = ((origin.0 / 1024.0).round() * 1024.0, (origin.1 / 1024.0).round() * 1024.0);
    air.origin = origin;
    let n = texels;
    let per = n * n;
    let len = list.len() * per;
    let mut sq: Vec<Square> = vec![[0.0; 8]; len];
    let (colour, old_colour, kinds) = (&air.colour, &air.old_colour, &air.kinds);
    type New = Vec<(((i64, i64), MatId), [u8; 3])>;
    // (At most COLOURS_NEW worked out a list: past that, a cell is drawn
    // in its material's own colour until a later list gets to it. Ground
    // shown falling into place after a big slump was 700,000 new cells at
    // once, a 200 ms frame.)
    let budget = std::sync::atomic::AtomicIsize::new(COLOURS_NEW as isize);
    // (Lit by the blasts' light as the ground under it is: see
    // fx::LightField.)
    let light = crate::fx::LIGHT.lock().unwrap().clone();
    // Blasts' infernos: rock in the air in one glows with its heat,
    // yellow-orange near its heart to red further out, and darkens with
    // its smoke (look::Inferno). (Drawn in its own colours, the dome's broken
    // rock stood clean and striped over the fire and smoke: "they need to be
    // blended into the inferno", Benjamin, 4 Dec.)
    let infernos = crate::look::infernos();
    let in_fire = |x: f64, y: f64, c: [u8; 3], g: f32| -> [u8; 3] {
        let mut c = [c[0] as f32, c[1] as f32, c[2] as f32];
        for f in &infernos {
            let d = (x - f.x).hypot(y - f.y) / f.r.max(1.0);
            if d >= 1.0 {
                continue;
            }
            let k = (1.0 - d as f32).min(1.0);
            let k = k * k * (3.0 - 2.0 * k);
            // (In quarters, dithered by each cell's own roll `g`: blended
            // smoothly, the rock's colour ran through shades on no palette
            // (the critics, 8 Dec); stepped alike everywhere, the steps drew
            // arcs round the fire.)
            let quarter = |x: f32| ((x * 4.0 + g).round() / 4.0).max(0.0);
            if f.heat > 0.02 {
                let e = crate::look::FIRE.at(0.3 + 0.45 * d + 0.3 * (1.0 - f.heat as f64));
                let t = quarter((0.75 * k * f.heat.sqrt()).min(0.8));
                for i in 0..3 {
                    c[i] += (e[i] * 255.0 - c[i]) * t;
                }
            }
            let dark = quarter(0.45 * k * f.smoke);
            for i in 0..3 {
                c[i] *= 1.0 - dark;
            }
        }
        [c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8]
    };
    // (The ground's radius over a cell, the dear part of its colour, kept
    // for the last metre of arc looked at: a falling column's cells are
    // listed one after another, nearly all under the same metre of ground.
    // Worked out cell by cell, only 60,000 could be a list, and the rest of
    // a big collapse fell in its materials' plain colours, pale stripes, for
    // the first frames; 30 Nov.)
    let arc = p.radius.max(1.0);
    let colour_of = |a: &AirCell, new: &mut New, last: &mut ((i64, i64), f64)| -> [u8; 3] {
        if let Some(&c) = colour.get(&(a.home, a.m)) {
            return c;
        }
        if let Some(&c) = old_colour.get(&(a.home, a.m)) {
            new.push(((a.home, a.m), c));
            return c;
        }
        if budget.fetch_sub(1, std::sync::atomic::Ordering::Relaxed) <= 0 {
            // (Past the budget: its colour as if well under the ground, as
            // most of it is, without the dear look-up of the ground's
            // radius over it; worked out properly in a later list. Its
            // material's own colour, unshaded, drew a big collapse in pale
            // stripes; 30 Nov.)
            let r = ((a.home.0 as f64 + 0.5).powi(2) + (a.home.1 as f64 + 0.5).powi(2)).sqrt();
            return dft_sim::render::colour_at(p, a.m, a.home.0, a.home.1, r + 100.0);
        }
        let (fx, fy) = (a.home.0 as f64 + 0.5, a.home.1 as f64 + 0.5);
        let rr = (fx * fx + fy * fy).sqrt().max(1e-9);
        let (ux, uy) = (fx / rr, fy / rr);
        let k = ((ux * arc).round() as i64, (uy * arc).round() as i64);
        if last.0 != k || last.1.is_nan() {
            *last = (k, p.surface_radius(ux, uy));
        }
        let c = dft_sim::render::colour_at(p, a.m, a.home.0, a.home.1, last.1);
        new.push(((a.home, a.m), c));
        c
    };
    // Neighbours by where they were cut from (for the bevels, close in).
    let homes: HashMap<(i64, i64), MatId, dft_sim::swarm::Fast> = if n >= 4 { list.iter().map(|a| (a.home, a.m)).collect() } else { HashMap::default() };
    let lg = n.trailing_zeros() as f32 * 81.0;
    const RUN: usize = 1024;
    let fresh: Vec<New> = crate::sim::draw_pool().install(|| {
        sq.par_chunks_mut(RUN * per)
            .zip(list.par_chunks(RUN))
            .map(|(out, cells)| {
                let mut new = Vec::new();
                let mut last = ((i64::MIN, i64::MIN), f64::NAN);
                let mut k = 0;
                for a in cells {
                    let base = colour_of(a, &mut new, &mut last);
                    // (Ground pouring down in place, `between`, is in the
                    // ground: a blast's flash lit it as pale lines down
                    // through the rock; 7 Dec.)
                    let base = match &light {
                        Some(l) if !a.between => l.lit(a.x, a.y, base),
                        _ => base,
                    };
                    // (Not ground pouring down in place, `between`: the
                    // broken rock over a charge settling into its room while
                    // the dome rose glowed as a curtain of orange streaks;
                    // 7 Dec.)
                    let base = if infernos.is_empty() || a.between { base } else { in_fire(a.x, a.y, base, dft_sim::noise::unit(dft_sim::noise::hash(0xF1AE, a.home.0, a.home.1, 0)) as f32 - 0.5) };
                    let (x, y) = ((a.x - origin.0) as f32, (a.y - origin.1) as f32);
                    let (kind, (hx, hy)) = (kinds.get(a.m as usize).copied().unwrap_or(tx::Kind::Rock), a.home);
                    let sides = if n >= 4 {
                        let ns = [(hx, hy + 1), (hx, hy - 1), (hx - 1, hy), (hx + 1, hy)];
                        Sides { open: ns.map(|q| !homes.contains_key(&q)), other: ns.map(|q| homes.get(&q) != Some(&a.m)) }
                    } else {
                        Sides::default()
                    };
                    for j in 0..n {
                        for i in 0..n {
                            // (One square a cell: still its texture's value at its middle, as the
                            // tiles draw a cell a pixel across, so it keeps the ground's cell-to-cell
                            // grain; a whole clump's square stays plain.)
                            let c = if n == 1 {
                                if a.size > 1 { base } else { tx::texel(kind, base, hx, hy, 0.5, 0.5, 1.0, sides) }
                            } else {
                                let (u, w) = ((i as f64 + 0.5) / n as f64, (j as f64 + 0.5) / n as f64);
                                tx::texel(kind, base, hx, hy, u, w, n as f64, sides)
                            };
                            let bits = u32::from_le_bytes([c[0], c[1], c[2], 255]);
                            // (Pouring ground: 400 on, see shaders/air.wgsl.)
                            let between = if a.between { 400.0 } else { 0.0 };
                            // (A whole clump drawn as one square: 1000 on,
                            // its side in cells; see shaders/air.wgsl.)
                            // (2000 on: such a square of pouring ground,
                            // kept between its last two places as any is.)
                            let code = if a.size > 1 { (if a.between { 2000.0 } else { 1000.0 }) + a.size as f32 } else { (i + 9 * j) as f32 + lg + between };
                            out[k] = [x, y, a.angle, code, a.vx, a.vy, a.spin, f32::from_bits(bits)];
                            k += 1;
                        }
                    }
                }
                new
            })
            .collect()
    });
    air.colour.extend(fresh.into_iter().flatten());
    air.count = len;
    // Room for them: grown to twice what's needed when short (the mesh's
    // corners made anew, and the buffer grows with it), else the same
    // buffer written.
    if len > air.room {
        air.room = (len * 2).next_power_of_two();
        if meshes.insert(&air.mesh, corners(air.room)).is_err() {
            return;
        }
    }
    let size = (air.room * std::mem::size_of::<Square>()) as u64;
    if let Some(mut b) = buffers.get_mut(&air.squares) {
        b.data = ShaderBufferData::Initialized { data: sq.into(), buffer_size: size };
    }
}

/// A big falling column (or ground shown settling) cell by cell, as the
/// simulation lists the rest (see dft_sim::pour::RunDraw).
fn push_run(r: &dft_sim::pour::RunDraw, out: &mut Vec<AirCell>) {
    let tick = TICK_S as f64;
    let (dx, dy) = (r.dn.0 as f64, r.dn.1 as f64);
    let (bx, by) = (r.base.0 as f64 + 0.5, r.base.1 as f64 + 0.5);
    let (sx, sy) = if r.settle { (-dx, -dy) } else { (dx, dy) };
    let (vx, vy) = ((sx * (r.off - r.prev) / tick) as f32, (sy * (r.off - r.prev) / tick) as f32);
    for (k, &(home, m)) in r.cells.iter().enumerate() {
        let (px, py) = if r.settle { (home.0 as f64 + 0.5 - dx * r.prev, home.1 as f64 + 0.5 - dy * r.prev) } else { (bx + dx * (r.prev - k as f64), by + dy * (r.prev - k as f64)) };
        out.push(AirCell { x: px, y: py, angle: 0.0, home, m, vx, vy, spin: 0.0, between: true, size: 1 });
    }
}
