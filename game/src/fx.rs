//! Light and small effects, as the swarm mockup does them.
//!
//! **One lighting engine** (the mockup's `emit` / `lightPass`): anything
//! lit or hot says so each frame (`emit`: where, how far its light reaches,
//! its colour, how strong); every light is added into a light map on the
//! 1 m grid, falling off with distance, then laid over the scene in stepped
//! bands (no smooth gradients): strongly on solid blocks, which it lights,
//! and faintly in open space, as a dithered haze. Coarser cells when zoomed
//! far out.
//!
//! **Effects** (`spark`, `smoke`, `dust`): small loose blocks with a life of
//! their own, falling toward the body (sparks), drifting up and spreading
//! (smoke, dust). Drawn in whole blocks like everything else.
//!
//! Anything may add lights and effects from anywhere during a frame (they go
//! into a queue); this module draws them last, over the ground and machines.

use crate::view::View;
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use std::sync::Mutex;

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        // (Lights added during a frame are drawn by the next one at the latest.)
        app.add_systems(PostUpdate, (draw, flash_and_shake));
    }
}

/// Light on solid blocks and in open space (the mockup's LIGHT_SOLID and
/// LIGHT_AIR), and the bands it is stepped in.
const LIGHT_SOLID: f32 = 0.62;
const LIGHT_AIR: f32 = 0.16;
/// How far light gets into solid ground from open space (m): rock is lit at
/// its face, fading to nothing this deep. (Until 4 Dec every solid block a
/// light reached was lit, however much rock lay between: a blast's light
/// underground shone up through the rock in a glowing cone, a light over
/// the ground lit a half disc down into it. Molten rock glows all through.)
const SKIN_M: f64 = 3.0;
/// The ground's top, for what open space is under it (not lit), is the
/// highest within this far either side (m).
const TOP_SPAN_M: f64 = 6.0;
const BANDS: f32 = 6.0;
/// Light-map cells drawn at most (coarser cells when zoomed out).
const MAX_CELLS: f64 = 70_000.0;
/// Effects alive at once, at most.
const MAX_FX: usize = 3000;

/// A light this frame: where (m), how far it reaches (m), and its colour
/// times strength (0-1 a channel at full).
#[derive(Clone, Copy)]
struct Emit {
    x: f64,
    y: f64,
    r: f64,
    c: [f32; 3],
}

#[derive(Clone, Copy)]
enum Kind {
    Spark,
}

#[derive(Clone, Copy)]
struct Bit {
    kind: Kind,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    age: f32,
    life: f32,
    c: [f32; 3],
}

struct Queue {
    lights: Vec<Emit>,
    /// Light taken away (the black hole's dark flash): (x, y, inner, outer radius, factor).
    dims: Vec<(f64, f64, f64, f64, f32)>,
    glows: Vec<Glow>,
    new: Vec<Bit>,
    rng: u64,
    /// The screen shaking (pixels),
    /// this frame (see `flash_now`).
    shake_now: f32,
    shake_t: f64,
}

static QUEUE: Mutex<Queue> = Mutex::new(Queue { lights: Vec::new(), dims: Vec::new(), glows: Vec::new(), new: Vec::new(), rng: 0x5EED, shake_now: 0.0, shake_t: 0.0 });

/// The screen shaking (up to `s` pixels), this frame only, at least `s`:
/// what makes it (a charge going off) sets it every frame as it dies away
/// by the game's clock. (A blast's flash is a light now, `emit`: until 9 Dec
/// it was a white sheet over the whole window, `f` here.)
pub fn flash_now(_f: f32, s: f32) {
    let mut q = QUEUE.lock().unwrap();
    q.shake_now = q.shake_now.max(s);
}

fn rand(q: &mut Queue) -> f64 {
    q.rng = q.rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    (q.rng >> 11) as f64 / (1u64 << 53) as f64
}

/// Parts left out, to see what draws what (`DFT_HIDE`, letters): `l` lights,
/// `g` glowing ground's light, `c` blasts' beats (cine.rs), `k` living lava,
/// `s` sparks, `f` an open blast's flung fire, `a` rock in the air, `u` the
/// dust an air blast's wind lifts (flow.rs), `r` big falling columns zoomed
/// out (runs.rs), `e` a crater's vented gas and dust (drones.rs `vents`),
/// `b` a crater's base surge, `x` an open blast's fireball.
pub fn hidden(c: char) -> bool {
    static H: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    H.get_or_init(|| std::env::var("DFT_HIDE").unwrap_or_default()).contains(c)
}

/// A light at (x, y) this frame (world metres): reach `r` m, colour `c`
/// (sRGB 0-255), strength `i` (the mockup's emit).
/// Dim the light between `r_in` and `r_out` m of (x, y) to `f` of itself this frame (the black
/// hole's dark flash: the director's E40: every lit cell drops a band, never painted on sky).
pub fn dim(x: f64, y: f64, r_in: f64, r_out: f64, f: f32) {
    if f >= 0.999 || r_out <= r_in {
        return;
    }
    let mut q = QUEUE.lock().unwrap();
    if q.dims.len() < 64 {
        q.dims.push((x, y, r_in, r_out, f.max(0.0)));
    }
}

pub fn emit(x: f64, y: f64, r: f64, c: [f32; 3], i: f32) {
    if i <= 0.01 || r <= 0.0 || hidden('l') {
        return;
    }
    let mut q = QUEUE.lock().unwrap();
    if q.lights.len() < 20_000 {
        q.lights.push(Emit { x, y, r, c: [c[0] / 255.0 * i, c[1] / 255.0 * i, c[2] / 255.0 * i] });
    }
}

/// Glowing ground (molten rock): a square from (x, y), `q` m a side, a share
/// `f` of it glowing, colour `c` (sRGB 0-255), strength `i`. Its light
/// spills GLOW_REACH_M round it, the same in metres at every zoom.
pub fn glow(x: f64, y: f64, q: f64, f: f32, c: [f32; 3], i: f32) {
    if f <= 0.0 || i <= 0.01 || hidden('g') {
        return;
    }
    let mut g = QUEUE.lock().unwrap();
    if g.glows.len() < 100_000 {
        let k = f * i / 255.0;
        g.glows.push(Glow { x, y, q, c: [c[0] * k, c[1] * k, c[2] * k] });
    }
}

/// How far glowing ground's light spills (m).
const GLOW_REACH_M: f64 = 14.0;

/// Glowing ground this frame: a square (corner, side, m) and its colour
/// times strength times the share of it glowing.
#[derive(Clone, Copy)]
struct Glow {
    x: f64,
    y: f64,
    q: f64,
    c: [f32; 3],
}

/// The fastest a spark is thrown (m/s): about the fastest molten rock a
/// blast or a lava fountain throws.
const SPARK_MAX_MPS: f64 = 250.0;

/// Sparks: `n` hot flecks thrown out from (x, y) at up to `speed` m/s
/// (the mockup's spark), `up` the way up there.
pub fn spark(x: f64, y: f64, n: usize, c: [f32; 3], speed: f64) {
    if hidden('s') {
        return;
    }
    let n = (n as f64 * crate::tune::spectacle(dft_sim::spectacle::Part::Sparks)).round() as usize;
    // (Never faster than SPARK_MAX_MPS: scaled by a blast's reach, a 10 Mt
    // fissure's embers left at over 1.4 km/s; accuracy critic, 11 Dec.)
    let speed = speed.min(SPARK_MAX_MPS);
    let mut q = QUEUE.lock().unwrap();
    for _ in 0..n {
        let a = rand(&mut q) * std::f64::consts::TAU;
        let v = speed * (0.3 + rand(&mut q));
        let life = 0.4 + rand(&mut q) as f32 * 0.7;
        let (ux, uy) = up_of(x, y);
        q.new.push(Bit { kind: Kind::Spark, x, y, vx: a.cos() * v + ux * 4.0, vy: a.sin() * v + uy * 4.0, age: 0.0, life, c });
    }
}

/// A puff of smoke rising from (x, y) (a laser's cut, a unit's exhaust):
/// a little warm soot poured into the smoke module's air (Benjamin, 12 Dec:
/// "remove all old smoke and replace it with the new entirely"; it was a
/// particle drawn as blocks of its own).
pub fn smoke(x: f64, y: f64, _c: [f32; 3]) {
    crate::smoke::pour_hot(x, y, 3.0, 1.5, 1.0, 0.25, 0.1, 0.0);
}

/// A blast's dust thrown up from (x, y) (a fissure's, a vent's), poured
/// into the smoke module's air over that ground.
pub fn blast_dust(x: f64, y: f64, c: [f32; 3], rise: f64, spread: f64, life: f32) {
    blast_dust_sized(x, y, c, rise, spread, life, 1.0);
}

/// `blast_dust` in blocks starting `size` metres across.
pub fn blast_dust_sized(x: f64, y: f64, _c: [f32; 3], rise: f64, spread: f64, life: f32, size: f32) {
    crate::smoke::pour(x, y, rise, spread, life, size);
}

/// Dust thrown up from (x, y): a pillar of it from a plume or a drill hole,
/// into the smoke module's air (its colour the ground's there).
pub fn dust(x: f64, y: f64, c: [f32; 3], rise: f64, spread: f64, life: f32) {
    dust_sized(x, y, c, rise, spread, life, 1.0);
}

/// Dust `size` metres across at first.
pub fn dust_sized(x: f64, y: f64, _c: [f32; 3], rise: f64, spread: f64, _life: f32, size: f32) {
    crate::smoke::pour_amount(x, y, rise, spread, size, 0.3);
}

/// Away from the body's centre at (x, y).
fn up_of(x: f64, y: f64) -> (f64, f64) {
    let r = (x * x + y * y).sqrt().max(1.0);
    (x / r, y / r)
}

/// The camera's shake this frame (see `flash_now`; as it dies away is up
/// to what sets it).
fn flash_and_shake(mut cams: Query<&mut Transform, With<Camera2d>>) {
    let (s, j) = {
        let mut q = QUEUE.lock().unwrap();
        // (Smooth: two waves each way at shaking speeds, in whole pixels.
        // A fresh random jump every frame read as jitter, not a shock.)
        let t = q.shake_t + 1.0 / 60.0;
        q.shake_t = t;
        let w = |a: f64, b: f64, p: f64| ((a * t + p).sin() * 0.62 + (b * t + 2.1 * p).sin() * 0.38) as f32 * 0.5;
        // (Four to eight swings a second: at 11 to 20, a new place every
        // few frames, the whole screen strobed: "lots of blinking",
        // Benjamin, 4 Dec.)
        let (a, b) = (w(27.0, 43.0, 0.3), w(31.0, 51.0, 1.7));
        let s = q.shake_now.round();
        q.shake_now = 0.0;
        (s, ((a * s).round() / s.max(1.0), (b * s).round() / s.max(1.0)))
    };
    for mut tf in cams.iter_mut() {
        tf.translation.x = j.0 * s;
        tf.translation.y = j.1 * s;
    }
}

#[derive(Resource)]
struct Meshes {
    bits: Handle<Mesh>,
    /// Sparks: light, added over what is below (glow.rs).
    sparks: Handle<Mesh>,
    light: Handle<Mesh>,
}

fn empty() -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3]);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3]);
    m
}

/// The light pass's light, laid on its cells, for what is drawn over it
/// to take too (rock in the air and pouring: air.rs, runs.rs). The light
/// is added at z 7.9, under the fog (nothing uncharted shows lit), and so
/// under the rock in the air at z 9: falling rubble was never lit by a
/// blast's glow, and showed as dark stripes against the lit rock round it
/// (2 Dec). Each cell's light as added to solid ground, in linear colour.
pub struct LightField {
    pub gx0: i64,
    pub gy0: i64,
    pub g: f64,
    pub gw: usize,
    pub gh: usize,
    pub add: Vec<[f32; 3]>,
}

impl LightField {
    /// The light added at (x, y) (m), if any.
    pub fn at(&self, x: f64, y: f64) -> Option<[f32; 3]> {
        let (i, j) = ((x / self.g).floor() as i64 - self.gx0, (y / self.g).floor() as i64 - self.gy0);
        if i < 0 || j < 0 || i >= self.gw as i64 || j >= self.gh as i64 {
            return None;
        }
        let c = self.add[j as usize * self.gw + i as usize];
        (c != [0.0; 3]).then_some(c)
    }

    /// The light at (x, y), read between the cells' middles (bilinear), for
    /// what is drawn finer than the cells (smoke at the ground's grain): the
    /// caller steps it at its own grain, so it doesn't show the cells as
    /// tiles (art critic, 9 Dec).
    pub fn at_smooth(&self, x: f64, y: f64) -> [f32; 3] {
        let (fx, fy) = (x / self.g - 0.5, y / self.g - 0.5);
        let (i, j) = (fx.floor() as i64, fy.floor() as i64);
        let (tx, ty) = ((fx - i as f64) as f32, (fy - j as f64) as f32);
        let get = |i: i64, j: i64| -> [f32; 3] {
            let (a, b) = (i - self.gx0, j - self.gy0);
            if a < 0 || b < 0 || a >= self.gw as i64 || b >= self.gh as i64 { [0.0; 3] } else { self.add[b as usize * self.gw + a as usize] }
        };
        let (c00, c10, c01, c11) = (get(i, j), get(i + 1, j), get(i, j + 1), get(i + 1, j + 1));
        let mut o = [0.0f32; 3];
        for k in 0..3 {
            o[k] = (c00[k] * (1.0 - tx) + c10[k] * tx) * (1.0 - ty) + (c01[k] * (1.0 - tx) + c11[k] * tx) * ty;
        }
        o
    }

    /// Colour `c` (sRGB) with the light at (x, y) added, as the light pass
    /// adds it to the ground.
    pub fn lit(&self, x: f64, y: f64, c: [u8; 3]) -> [u8; 3] {
        let Some(l) = self.at(x, y) else { return c };
        let k = Color::srgb_u8(c[0], c[1], c[2]).to_linear();
        let o = Color::linear_rgb(k.red + l[0], k.green + l[1], k.blue + l[2]).to_srgba();
        let b = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        [b(o.red), b(o.green), b(o.blue)]
    }
}

/// This frame's light (see `LightField`), for air.rs and runs.rs.
pub static LIGHT: std::sync::Mutex<Option<std::sync::Arc<LightField>>> = std::sync::Mutex::new(None);

fn lin(c: [f32; 3], a: f32) -> [f32; 4] {
    let k = Color::srgba(c[0].clamp(0.0, 1.0), c[1].clamp(0.0, 1.0), c[2].clamp(0.0, 1.0), a.clamp(0.0, 1.0)).to_linear();
    [k.red, k.green, k.blue, k.alpha]
}

#[allow(clippy::too_many_arguments)]
/// A plume shorter than this on screen (pixels) isn't drawn.
const PLUME_MIN_PX: f64 = 20.0;

/// (Profiling, DFT_LIGHTPROF) the light pass's stages, ns: lights laid out,
/// glowing ground, banding, solid lookups set up, solid looked up, ground's
/// top, skin depth, strips; printed every 60 frames.
static LPROF: [std::sync::atomic::AtomicU64; 8] = [const { std::sync::atomic::AtomicU64::new(0) }; 8];

fn lprof(i: usize, t: &mut std::time::Instant) {
    LPROF[i].fetch_add(t.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    *t = std::time::Instant::now();
    if i == 7 && dft_sim::flag!("DFT_LIGHTPROF") {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        if N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 60 == 59 {
            let v: Vec<f64> = LPROF.iter().map(|a| a.swap(0, std::sync::atomic::Ordering::Relaxed) as f64 / 1e6 / 60.0).collect();
            eprintln!("lightprof per frame: lights {:.2} glows {:.2} bands {:.2} setup {:.2} solid {:.2} top {:.2} skin {:.2} strips {:.2} ms", v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]);
        }
    }
}

fn draw(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut add_materials: ResMut<Assets<crate::glow::AddMaterial>>,
    handles: Option<Res<Meshes>>,
    view: Res<View>,
    time: Res<Time<Real>>,
    body: Res<crate::Body>,
    run: Option<Res<crate::Run>>,
    mut bits: Local<Vec<Bit>>,
    mut plumes: Local<Vec<(f64, f64, f32, f32)>>,
    mut ground: Local<bevy::platform::collections::HashMap<(i64, i64), bool>>,
    mut ground_body: Local<usize>,
    tiles: Res<crate::tiles::Tiles>,
    mut perf: ResMut<crate::log::Perf>,
    fleet: Res<crate::drones::Fleet>,
) {
    let _timed = crate::log::Timed::new(&mut perf, crate::log::P_LIGHTS);
    let Some(h) = handles else {
        let bits_h = meshes.add(empty());
        let sparks_h = meshes.add(empty());
        let light_h = meshes.add(empty());
        crate::log::name_mesh(&bits_h, "fx bits");
        crate::log::name_mesh(&sparks_h, "fx sparks");
        crate::log::name_mesh(&light_h, "fx light");
        commands.spawn((Mesh2d(sparks_h.clone()), MeshMaterial2d(add_materials.add(crate::glow::AddMaterial::default())), Transform::from_xyz(0.0, 0.0, 13.9), NoFrustumCulling));
        // Effects behind the machines (haulers and specialists at z 14),
        // over the cutters; an explosion (z 15) over them (Benjamin, 26
        // Nov: sparks and smoke were drawn in front of the sapper).
        commands.spawn((Mesh2d(bits_h.clone()), MeshMaterial2d(materials.add(ColorMaterial::default())), Transform::from_xyz(0.0, 0.0, 13.8), NoFrustumCulling));
        // The light is added over what it falls on (see glow.rs): the
        // ground and plants, under the fog (z 8), so nothing uncharted shows
        // lit (Benjamin, 26 Nov: lava light showed through the fog).
        commands.spawn((Mesh2d(light_h.clone()), MeshMaterial2d(add_materials.add(crate::glow::AddMaterial::default())), Transform::from_xyz(0.0, 0.0, 7.9), NoFrustumCulling));
        commands.insert_resource(Meshes { bits: bits_h, sparks: sparks_h, light: light_h });
        return;
    };
    // (On the game's clock, as the blasts they come from: on the real one,
    // sparks flew on while the game was slowed or paused and a film's shots
    // caught them out of step with the blast; accuracy critic, 11 Dec.)
    let dt = fleet.step().min(0.1) as f32;
    let (lights, glows, new, dims) = {
        let mut q = QUEUE.lock().unwrap();
        (std::mem::take(&mut q.lights), std::mem::take(&mut q.glows), std::mem::take(&mut q.new), std::mem::take(&mut q.dims))
    };
    let (l, b, r, t) = view.bounds();
    // A block of `m` metres at world (x, y) (its lower-left corner), on whole
    // pixels.
    let quad = |pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, x: f64, y: f64, m: f64, c: [f32; 4]| {
        let a = view.to_screen(x, y);
        let z = view.to_screen(x + m, y + m);
        let (x0, y0, x1, y1) = (a.x.round(), a.y.round(), z.x.round().max(a.x.round() + 1.0), z.y.round().max(a.y.round() + 1.0));
        pos.extend_from_slice(&[[x0, y0, 0.0], [x1, y0, 0.0], [x1, y1, 0.0], [x0, y0, 0.0], [x1, y1, 0.0], [x0, y1, 0.0]]);
        col.extend_from_slice(&[c; 6]);
    };

    // (Timed by part for traces: performance sub-milestone, 11 Dec.)
    let mut sec = Some(bevy::log::info_span!("fx plumes").entered());
    // ---- Plumes: a column of dust over the mouth while the broken rock
    // blasts out, glowing at the vent (the proving ground's plume) ----
    if let Some(run) = &run {
        for (x, y, pw) in std::mem::take(&mut run.0.out.lock().plumes) {
            let dur = 0.6 + 0.35 * (pw * 3.0).max(1.0).log10();
            plumes.push((x, y, pw, dur + 0.6));
        }
    }
    // (Benjamin, 25 Nov: a plume is as big as its blast, so a big one shows
    // from far out; one that would be only a few pixels isn't drawn. Its
    // column is about 126 m times the square root of its power high; zoomed
    // out its dust comes in bigger blocks, a couple of pixels each.)
    sec.take();
    sec = Some(bevy::log::info_span!("fx gore").entered());
    // ---- Gore: an animal burst by an abductor's laser (Benjamin, 25 Nov:
    // for fun). A red burst, chunks thrown, a red mist settling. ----
    if let Some(run) = &run {
        for (x, y, kg) in std::mem::take(&mut run.0.out.lock().gore) {
            let n = (4.0 + kg / 25.0).min(24.0) as usize;
            spark(x, y + 1.0, n, [200.0, 30.0, 40.0], 18.0);
            spark(x, y + 1.0, n / 3 + 1, [150.0, 40.0, 48.0], 10.0);
            for _ in 0..(n / 2 + 2) {
                dust(x, y + 1.0, [140.0, 20.0, 28.0], 3.0, 6.0, 2.5);
            }
            emit(x, y + 1.0, 8.0, [255.0, 80.0, 60.0], 1.2);
        }
    }
    let mpp = view.mpp.max(1e-6);
    plumes.retain_mut(|p| {
        p.3 -= dt;
        if p.3 <= 0.0 {
            return false;
        }
        let tall_px = 126.0 * (p.2 as f64).max(0.0).sqrt() / mpp;
        if tall_px < PLUME_MIN_PX {
            return true;
        }
        let block = (2.0 * mpp).max(1.0).min(126.0 * (p.2 as f64).sqrt() / 20.0) as f32;
        let mut q = QUEUE.lock().unwrap();
        if rand(&mut q) < 0.9 {
            drop(q);
            dust_sized(p.0, p.1 + 2.0, [110.0, 100.0, 88.0], (14.0 + 14.0) * 0.75 * (p.2 as f64).sqrt(), 6.0 * block as f64, 6.0, block);
        } else {
            drop(q);
        }
        emit(p.0, p.1, 6.0 * block as f64, [255.0, 170.0, 80.0], 0.8);
        true
    });
    let new = {
        let mut q = QUEUE.lock().unwrap();
        let mut n = new;
        n.append(&mut q.new);
        n
    };

    sec.take();
    sec = Some(bevy::log::info_span!("fx effects").entered());
    // ---- Effects ----
    for nb in new {
        if bits.len() < MAX_FX {
            bits.push(nb);
        }
    }
    let mut pos = Vec::new();
    let mut col = Vec::new();
    // (Sparks go out in solid ground: flying on through it, a blast's sparks
    // twinkled white all through the rock under it: "little checkerboards of
    // white blocks underground", Benjamin, 4 Dec.)
    let spark_mirror = run.as_ref().map(|r| r.0.mirror.read_recursive());
    let in_rock = |x: f64, y: f64| -> bool {
        let (cx, cy) = (x.floor() as i64, y.floor() as i64);
        let m = spark_mirror.as_ref().and_then(|m| m.get(cx, cy)).unwrap_or_else(|| body.0.material(cx, cy));
        m != dft_sim::materials::VACUUM
    };
    bits.retain_mut(|p| {
        p.age += dt;
        if p.age >= p.life {
            return false;
        }
        if matches!(p.kind, Kind::Spark) && in_rock(p.x, p.y) {
            return false;
        }
        let (ux, uy) = up_of(p.x, p.y);
        let d = dt as f64;
        match p.kind {
            Kind::Spark => {
                // The body's own pull there (Benjamin, 26 Nov: gravity from
                // the body's mass; on a small one, what is thrown hard
                // flies off into space).
                let (gx, gy) = dft_sim::bodies::pull(&body.0, p.x, p.y);
                p.vx += gx * d;
                p.vy += gy * d;
                let _ = (ux, uy);
            }
        }
        p.x += p.vx * d;
        p.y += p.vy * d;
        true
    });
    drop(spark_mirror);
    let (mut spos, mut scol) = (Vec::new(), Vec::new());
    let mut spark_lights = 0;
    for p in bits.iter() {
        if p.x < l - 10.0 || p.x > r + 10.0 || p.y < b - 10.0 || p.y > t + 10.0 {
            continue;
        }
        let f = 1.0 - p.age / p.life;
        match p.kind {
            Kind::Spark => {
                // Light, added, fading in three steps (the mockup's sparks);
                // every fourth lights the ground round it a little.
                let k = (f * 3.0).ceil() / 3.0;
                let c = lin([p.c[0] / 255.0, p.c[1] / 255.0, p.c[2] / 255.0], 1.0);
                quad(&mut spos, &mut scol, p.x.floor(), p.y.floor(), 1.0, [c[0] * k, c[1] * k, c[2] * k, 1.0]);
                spark_lights += 1;
                if spark_lights % 4 == 0 && spark_lights < 400 {
                    emit(p.x, p.y, 3.0, p.c, 0.3 * k);
                }
            }
        }
    }
    if pos.is_empty() {
        pos.extend_from_slice(&[[0.0; 3]; 3]);
        col.extend_from_slice(&[[0.0; 4]; 3]);
    }
    if let Some(m) = meshes.get_mut(&h.bits) {
        let m = m.into_inner();
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    }
    if spos.is_empty() {
        spos.extend_from_slice(&[[0.0; 3]; 3]);
        scol.extend_from_slice(&[[0.0; 4]; 3]);
    }
    if let Some(m) = meshes.get_mut(&h.sparks) {
        let m = m.into_inner();
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, spos);
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, scol);
    }

    sec.take();
    sec = Some(bevy::log::info_span!("fx melt").entered());
    // ---- Melt left by a blast glows, flickering, until it cools ----
    let mut lights = lights;
    if let Some(run) = &run {
        let tt = time.elapsed_secs_f64();
        // (Which cells are melt, looked up ten times a second over the view
        // and a margin, not every frame: every cell in view looked at each
        // frame, a 10 Mt blast seen close in spent 2 ms a frame on it;
        // performance sub-milestone, 11 Dec. Melt cools over seconds. Its
        // flicker still every frame.)
        static MELT: std::sync::Mutex<((i64, i64, i64, i64), f64, Vec<(i64, i64)>)> = std::sync::Mutex::new(((0, 0, 0, 0), f64::NEG_INFINITY, Vec::new()));
        let mut cache = MELT.lock().unwrap_or_else(|e| e.into_inner());
        let key = ((l / 32.0).floor() as i64, (b / 32.0).floor() as i64, (r / 32.0).ceil() as i64, (t / 32.0).ceil() as i64);
        if cache.0 != key || !(0.0..0.1).contains(&(tt - cache.1)) {
            let m = run.0.mirror.read_recursive();
            let mut cells = Vec::new();
            m.looks_in(key.0 * 32 - 4, key.2 * 32 + 4, key.1 * 32 - 4, key.3 * 32 + 4, |c, k| {
                if k == dft_sim::world::Look::MELT && cells.len() < 4000 {
                    cells.push(c);
                }
            });
            *cache = (key, tt, cells);
        }
        for &c in &cache.2 {
            let fl = 0.8 + 0.2 * ((tt * 6.0 + c.0 as f64 * 0.7 + c.1 as f64 * 1.3).sin() as f32);
            let i = 0.45 * fl;
            lights.push(Emit { x: c.0 as f64 + 0.5, y: c.1 as f64 + 0.5, r: 4.0, c: [255.0 / 255.0 * i, 150.0 / 255.0 * i, 60.0 / 255.0 * i] });
        }
    }

    sec.take();
    sec = Some(bevy::log::info_span!("fx light pass").entered());
    let _ = &sec;
    // ---- The light pass ----
    let mut pos = Vec::new();
    let mut col = Vec::new();
    let lights: Vec<Emit> = lights.into_iter().filter(|e| e.x + e.r >= l && e.x - e.r <= r && e.y + e.r >= b && e.y - e.r <= t).collect();
    let gr = crate::tune::screen("glow_reach_m", GLOW_REACH_M);
    let glows: Vec<Glow> = glows.into_iter().filter(|e| e.x + e.q + gr >= l && e.x - gr <= r && e.y + e.q + gr >= b && e.y - gr <= t).collect();
    // (No light this frame, until it is laid out below.)
    *LIGHT.lock().unwrap() = None;
    if !lights.is_empty() || !glows.is_empty() {
        let mut lpt = std::time::Instant::now();
        let mut lsec = Some(bevy::log::info_span!("fx lp lights").entered());
        // The visible cells, coarser when zoomed far out.
        let (vx0, vx1, vy0, vy1) = (l.floor() - 1.0, r.ceil() + 1.0, b.floor() - 1.0, t.ceil() + 1.0);
        let g = ((vx1 - vx0) * (vy1 - vy0) / MAX_CELLS).sqrt().ceil().max(1.0);
        let (gx0, gy0) = ((vx0 / g).floor() as i64, (vy0 / g).floor() as i64);
        let gw = ((vx1 / g).ceil() as i64 - gx0 + 1) as usize;
        let gh = ((vy1 / g).ceil() as i64 - gy0 + 1) as usize;
        let mut buf = vec![[0.0f32; 3]; gw * gh];
        let mut lit: Vec<usize> = Vec::new();
        // Each light gives the same light in all whatever the cells' size:
        // a light small beside the cells (zoomed out) is spread thin over the
        // cell it is in, not stamped across it whole (Benjamin, 26 Nov: a
        // blast's glow grew as the view zoomed out).
        let (cells_x, cells_y) = (gw as i64, gh as i64);
        let add = |buf: &mut Vec<[f32; 3]>, lit: &mut Vec<usize>, i: i64, j: i64, c: [f32; 3], f: f32| {
            if i < 0 || j < 0 || i >= cells_x || j >= cells_y {
                return;
            }
            let o = j as usize * gw + i as usize;
            if buf[o] == [0.0; 3] {
                lit.push(o);
            }
            buf[o][0] += c[0] * f;
            buf[o][1] += c[1] * f;
            buf[o][2] += c[2] * f;
        };
        for e in &lights {
            let i0 = (((e.x - e.r) / g).floor() as i64 - gx0).max(0);
            let i1 = (((e.x + e.r) / g).floor() as i64 - gx0).min(gw as i64 - 1);
            let j0 = (((e.y - e.r) / g).floor() as i64 - gy0).max(0);
            let j1 = (((e.y + e.r) / g).floor() as i64 - gy0).min(gh as i64 - 1);
            let fall = |i: i64, j: i64| -> f32 {
                let dx = ((i + gx0) as f64 + 0.5) * g - e.x;
                let dy = ((j + gy0) as f64 + 0.5) * g - e.y;
                let d = (dx * dx + dy * dy).sqrt() / e.r;
                if d >= 1.0 { 0.0 } else { ((1.0 - d) * (1.0 - d)) as f32 }
            };
            // All its light, in cells: (1 - d)^2 over the disc is pi r^2 / 6.
            let whole = (std::f64::consts::PI * e.r * e.r / 6.0 / (g * g)) as f32;
            let mut scale = 1.0f32;
            if e.r < 4.0 * g {
                let mut sum = 0.0f32;
                for j in j0..=j1 {
                    for i in i0..=i1 {
                        sum += fall(i, j);
                    }
                }
                if sum <= 0.0 {
                    // Inside one cell: all its light there.
                    add(&mut buf, &mut lit, (e.x / g).floor() as i64 - gx0, (e.y / g).floor() as i64 - gy0, e.c, whole);
                    continue;
                }
                scale = whole / sum;
            }
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let f = fall(i, j);
                    if f > 0.0 {
                        add(&mut buf, &mut lit, i, j, e.c, f * scale);
                    }
                }
            }
        }
        // Light taken away (the dark flash): every lit cell in the ring scaled down.
        for &(x, y, r_in, r_out, f) in &dims {
            let i0 = (((x - r_out) / g).floor() as i64 - gx0).max(0);
            let i1 = (((x + r_out) / g).floor() as i64 - gx0).min(gw as i64 - 1);
            let j0 = (((y - r_out) / g).floor() as i64 - gy0).max(0);
            let j1 = (((y + r_out) / g).floor() as i64 - gy0).min(gh as i64 - 1);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    let dx = ((i + gx0) as f64 + 0.5) * g - x;
                    let dy = ((j + gy0) as f64 + 0.5) * g - y;
                    let d = (dx * dx + dy * dy).sqrt();
                    if d >= r_in && d <= r_out {
                        let o = j as usize * gw + i as usize;
                        buf[o] = [buf[o][0] * f, buf[o][1] * f, buf[o][2] * f];
                    }
                }
            }
        }
        lprof(0, &mut lpt);
        lsec.take();
        lsec = Some(bevy::log::info_span!("fx lp glows").entered());
        // Glowing ground: laid on the cells by how much of each glows, then
        // spread GLOW_REACH_M round (two passes of a box blur each way).
        // (Cells mostly glowing are molten: solid, no need to look them up.)
        let mut molten: Vec<bool> = Vec::new();
        if !glows.is_empty() {
            let mut gb = vec![[0.0f32; 3]; gw * gh];
            let mut cover = vec![0.0f32; gw * gh];
            for e in &glows {
                let i0 = ((e.x / g).floor() as i64 - gx0).max(0);
                let i1 = (((e.x + e.q) / g).ceil() as i64 - 1 - gx0).max(i0).min(gw as i64 - 1);
                let j0 = ((e.y / g).floor() as i64 - gy0).max(0);
                let j1 = (((e.y + e.q) / g).ceil() as i64 - 1 - gy0).max(j0).min(gh as i64 - 1);
                // (Each cell by the share of it the square covers: squares
                // and cells of different sizes add up evenly.)
                let over = |a0: f64, a1: f64, b0: f64| (a1.min(b0 + g) - a0.max(b0)).max(0.0) / g;
                for j in j0..=j1 {
                    let ky = over(e.y, e.y + e.q, (j + gy0) as f64 * g);
                    for i in i0..=i1 {
                        let k = (over(e.x, e.x + e.q, (i + gx0) as f64 * g) * ky) as f32;
                        let o = j as usize * gw + i as usize;
                        cover[o] += k;
                        gb[o][0] += e.c[0] * k;
                        gb[o][1] += e.c[1] * k;
                        gb[o][2] += e.c[2] * k;
                    }
                }
            }
            molten = cover.iter().map(|&k| k >= 0.5).collect();
            let h = (gr / (2.0 * g)).round() as usize;
            if h >= 1 {
                for _ in 0..2 {
                    blur(&mut gb, gw, gh, h, 1, gw);
                    blur(&mut gb, gh, gw, h, gw, 1);
                }
            }
            for (o, c) in gb.iter().enumerate() {
                if c[0].max(c[1]).max(c[2]) < 0.5 / BANDS {
                    continue;
                }
                if buf[o] == [0.0; 3] {
                    lit.push(o);
                }
                buf[o][0] += c[0].min(1.5);
                buf[o][1] += c[1].min(1.5);
                buf[o][2] += c[2].min(1.5);
            }
        }
        lprof(1, &mut lpt);
        lsec.take();
        lsec = Some(bevy::log::info_span!("fx lp bands").entered());
        let q = |v: f32| (v * BANDS).floor().min(BANDS * 1.5) / BANDS;
        // (Laid out for what is drawn over it to take too: see LightField.)
        {
            let mut add = vec![[0.0f32; 3]; gw * gh];
            // (Each band's linear value once, not three colour conversions
            // a lit cell: the same values; performance sub-milestone, 10 Dec.)
            let nb = (BANDS * 1.5) as usize + 1;
            let tab: Vec<f32> = (0..nb).map(|i| lin([i as f32 / BANDS * LIGHT_SOLID, 0.0, 0.0], 1.0)[0]).collect();
            let band = |v: f32| tab[((v * BANDS).floor().clamp(0.0, BANDS * 1.5)) as usize];
            for &o in &lit {
                let c = buf[o];
                if c[0].max(c[1]).max(c[2]) < 1.0 / BANDS {
                    continue;
                }
                add[o] = [band(c[0]), band(c[1]), band(c[2])];
            }
            *LIGHT.lock().unwrap() = Some(std::sync::Arc::new(LightField { gx0, gy0, g, gw, gh, add }));
        }
        lprof(2, &mut lpt);
        lsec.take();
        lsec = Some(bevy::log::info_span!("fx lp setup").entered());
        let p = &body.0;
        // (Ground falling in place counts as there: see look::Falling.)
        // (Made once a frame by the effects' drawing: look::share_falling.)
        let falling = match crate::look::take_falling(view.bounds()) {
            Some(f) => f,
            None => std::sync::Arc::new(match run.as_ref() {
                Some(r) => {
                    let (runs, chunks) = {
                        let o = r.0.out.lock();
                        (o.runs.clone(), o.chunks.clone())
                    };
                    let (l, b, rr, t) = view.bounds();
                    let (mw, mh) = (0.5 * (rr - l), 0.5 * (t - b));
                    crate::look::Falling::new(&runs).with_air(&chunks, (l - mw, b - mh, rr + mw, t + mh))
                }
                None => crate::look::Falling::default(),
            }),
        };
        let mirror = run.as_ref().map(|r| r.0.mirror.read());
        // Ground as generated: under the body's surface there or not,
        // kept from frame to frame (it never changes). (Asked of the
        // generator for each lit block, plants and all, a 10 Gt flash
        // lighting the whole screen was a 300 ms frame, then 30 ms a frame
        // while it glowed; 1 Dec.)
        // (Kept for one body: a cell's answer is the body's. Keyed by cell
        // alone and kept across a new body, it answered for the old one's
        // ground until it filled: the code review of 14 Dec.)
        let body_key = std::sync::Arc::as_ptr(&body.0) as usize;
        if ground.len() > 400_000 || *ground_body != body_key {
            *ground_body = body_key;
            ground.clear();
        }
        let known = &*ground;
        // (Exactly, caves and plants and all, when few blocks are lit; by
        // the surface's height when many are.)
        let rough = lit.len() > 8_000;
        let solid_at = |x: i64, y: i64| -> (bool, Option<bool>) {
            if let Some(m) = mirror.as_ref().and_then(|m| m.get(x, y)) {
                return (m != dft_sim::materials::VACUUM || falling.holds(x, y), None);
            }
            if let Some(&k) = known.get(&(x, y)) {
                return (k, None);
            }
            let k = if rough {
                let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
                let r = (fx * fx + fy * fy).sqrt().max(1e-9);
                r < p.surface_radius(fx / r, fy / r)
            } else {
                p.material(x, y) != dft_sim::materials::VACUUM
            };
            (k, Some(k))
        };
        lit.sort_unstable();
        // (Which blocks are solid is looked up for every lit block, the
        // generator answering for untouched ground: on all cores.)
        use bevy::tasks::{ComputeTaskPool, ParallelSlice};
        // Which lit blocks are solid (0 open, 1 solid; unlit ones are taken
        // as solid: light reaches open space through open space).
        lprof(3, &mut lpt);
        lsec.take();
        lsec = Some(bevy::log::info_span!("fx lp solid").entered());
        let parts = lit.par_chunk_map(ComputeTaskPool::get(), 1024, |_, chunk| {
            let mut out: Vec<(usize, bool)> = Vec::with_capacity(chunk.len());
            let mut learnt: Vec<((i64, i64), bool)> = Vec::new();
            for &o in chunk {
                // (Too dim to be drawn: not looked up.)
                let c = buf[o];
                if c[0].max(c[1]).max(c[2]) < 1.0 / BANDS {
                    continue;
                }
                let (i, j) = ((o % gw) as i64, (o / gw) as i64);
                let (wx, wy) = (((i + gx0) as f64) * g, ((j + gy0) as f64) * g);
                let half = (g / 2.0).floor();
                let at = ((wx + half) as i64, (wy + half) as i64);
                let (k, new) = solid_at(at.0, at.1);
                if let Some(k) = new {
                    learnt.push((at, k));
                }
                out.push((o, k));
            }
            (out, learnt)
        });
        let mut solid = vec![true; gw * gh];
        let mut buried = vec![false; gw * gh];
        for (out, learnt) in parts {
            ground.extend(learnt);
            for (o, k) in out {
                solid[o] = k;
            }
        }
        lprof(4, &mut lpt);
        lsec.take();
        lsec = Some(bevy::log::info_span!("fx lp top").entered());
        // Open space under the ground's top (a cave, a crack, a hole in a
        // blast's rubble) is not open to the light: it neither lights its
        // walls nor is lit. (Lit, under a fireball every buried hole's rim
        // shone white, flickering with it: "little checkerboards of white
        // blocks underground", Benjamin, 4 Dec.)
        let (_, heights, _) = tiles.paint_params();
        if let Some(h) = heights.filter(|h| !h.is_empty()) {
            let n = h.len();
            // (The highest within TOP_SPAN_M either side: a shaft or a slot
            // between columns of broken rock dips the ground's height there,
            // and the light shone down it as pale lines through the rock:
            // Benjamin, 7 Dec.)
            let top = |x: f64, y: f64| {
                let r = x.hypot(y).max(1.0);
                let t = (y.atan2(x).rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU) * n as f64;
                let span = ((TOP_SPAN_M / (std::f64::consts::TAU * r)) * n as f64).ceil() as i64;
                let i = t.floor() as i64;
                (i - span..=i + span + 1).map(|k| h[k.rem_euclid(n as i64) as usize] as f64).fold(f64::MIN, f64::max)
            };
            // (Asked on the drawing helpers, as it only reads: one lit block
            // after another, a 10 Mt blast's light took a millisecond here;
            // performance sub-milestone, 11 Dec.)
            let under: Vec<bool> = {
                use rayon::prelude::*;
                let solid = &solid;
                crate::sim::on_draw_pool(|| {
                    lit.par_iter()
                        .with_min_len(2048)
                        .map(|&o| {
                            if solid[o] {
                                return false;
                            }
                            let (i, j) = ((o % gw) as i64, (o / gw) as i64);
                            let (wx, wy) = (((i + gx0) as f64 + 0.5) * g, ((j + gy0) as f64 + 0.5) * g);
                            wx.hypot(wy) < top(wx, wy) - 2.0 * g
                        })
                        .collect()
                })
            };
            for (&o, &u) in lit.iter().zip(under.iter()) {
                if u {
                    solid[o] = true;
                    buried[o] = true;
                }
            }
        }
        // Nor is open space too narrow to see into (a crack, the slot beside
        // a column of broken rock falling): only open space wide both ways
        // takes the light (see `look::wide_open`; blocks not lit are taken
        // as open, so the sky running out of the lit patch is still wide).
        {
            let mut is_lit = vec![false; gw * gh];
            for &o in &lit {
                is_lit[o] = true;
            }
            let open: Vec<bool> = (0..gw * gh).map(|o| !is_lit[o] || !solid[o]).collect();
            let wide = crate::look::wide_open(&open, gw, gh, crate::look::wide_min(g));
            for &o in &lit {
                if !solid[o] && !wide[o] {
                    solid[o] = true;
                    buried[o] = true;
                }
            }
        }
        lprof(5, &mut lpt);
        lsec.take();
        lsec = Some(bevy::log::info_span!("fx lp skin").entered());
        // How many blocks into solid ground each lit block is (0 open or
        // molten, then 1, 2, ... next to it), up to the skin's depth.
        let skin = ((SKIN_M / g).ceil() as u8).max(1);
        let mut depth = vec![u8::MAX; gw * gh];
        for &o in &lit {
            if !solid[o] || molten.get(o).copied().unwrap_or(false) {
                depth[o] = 0;
            }
        }
        let mut deep: Vec<usize> = lit.iter().copied().filter(|&o| depth[o] == u8::MAX).collect();
        for d in 1..=skin {
            deep.retain(|&o| depth[o] == u8::MAX);
            for &o in &deep {
                let (i, j) = (o % gw, o / gw);
                let near = (i > 0 && depth[o - 1] == d - 1) || (i + 1 < gw && depth[o + 1] == d - 1) || (j > 0 && depth[o - gw] == d - 1) || (j + 1 < gh && depth[o + gw] == d - 1);
                if near {
                    depth[o] = d;
                }
            }
        }
        let parts = lit.par_chunk_map(ComputeTaskPool::get(), 1024, |_, chunk| {
            let mut out: Vec<(usize, [f32; 4])> = Vec::with_capacity(chunk.len());
            for &o in chunk {
                let c = buf[o];
                let m = c[0].max(c[1]).max(c[2]);
                if m < 1.0 / BANDS {
                    continue;
                }
                if buried[o] {
                    continue;
                }
                let (i, j) = ((o % gw) as i64, (o / gw) as i64);
                let d = depth[o];
                let solid = solid[o] || d > 0;
                // Thin light in open space is dithered: every other block.
                if !solid && m < 3.0 / BANDS && (i + j) & 1 == 1 {
                    continue;
                }
                // Into solid ground, fading over the skin (whole for the
                // block at its face).
                let f = if d == 0 { 1.0 } else if d == u8::MAX { 0.0 } else { (1.0 - (d as f64 - 1.0) * g / SKIN_M).max(0.0) as f32 };
                if f <= 0.0 {
                    continue;
                }
                let k = if solid { LIGHT_SOLID } else { LIGHT_AIR } * f;
                // Added over what is there: its own colour, as strong as it is.
                let cc = [q(c[0]) * k, q(c[1]) * k, q(c[2]) * k];
                if cc[0].max(cc[1]).max(cc[2]) <= 0.0 {
                    continue;
                }
                out.push((o, lin(cc, 1.0)));
            }
            out
        });
        lprof(6, &mut lpt);
        lsec.take();
        lsec = Some(bevy::log::info_span!("fx lp strips").entered());
        // Drawn in strips: a run of cells along a row lit the same is one
        // quad (a sea of lava is lit evenly, row on row).
        let mut run: Option<(usize, usize, [f32; 4])> = None;
        let strip = |pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, (o, n, c): (usize, usize, [f32; 4])| {
            let (i, j) = ((o % gw) as i64, (o / gw) as i64);
            let (wx, wy) = (((i + gx0) as f64) * g, ((j + gy0) as f64) * g);
            let a = view.to_screen(wx, wy);
            let z = view.to_screen(wx + g * n as f64, wy + g);
            let (x0, y0, x1, y1) = (a.x.round(), a.y.round(), z.x.round().max(a.x.round() + 1.0), z.y.round().max(a.y.round() + 1.0));
            pos.extend_from_slice(&[[x0, y0, 0.0], [x1, y0, 0.0], [x1, y1, 0.0], [x0, y0, 0.0], [x1, y1, 0.0], [x0, y1, 0.0]]);
            col.extend_from_slice(&[c; 6]);
        };
        for (o, c) in parts.into_iter().flatten() {
            match run {
                Some((o0, n, c0)) if o == o0 + n && o / gw == o0 / gw && c == c0 => run = Some((o0, n + 1, c0)),
                _ => {
                    if let Some(r) = run.take() {
                        strip(&mut pos, &mut col, r);
                    }
                    run = Some((o, 1, c));
                }
            }
        }
        if let Some(r) = run.take() {
            strip(&mut pos, &mut col, r);
        }
        lprof(7, &mut lpt);
        lsec.take();
    }
    if pos.is_empty() {
        pos.extend_from_slice(&[[0.0; 3]; 3]);
        col.extend_from_slice(&[[0.0; 4]; 3]);
    }
    if let Some(m) = meshes.get_mut(&h.light) {
        let m = m.into_inner();
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    }
}

/// A box blur of half-width `h` along lines of `n` cells (`along` apart in
/// `v`), `rows` lines, each `across` on from the last.
fn blur(v: &mut [[f32; 3]], n: usize, rows: usize, h: usize, along: usize, across: usize) {
    let w = (2 * h + 1) as f32;
    let mut line = vec![[0.0f32; 3]; n];
    for r in 0..rows {
        let at = |i: usize| r * across + i * along;
        for (i, c) in line.iter_mut().enumerate() {
            *c = v[at(i)];
        }
        let mut sum = [0.0f32; 3];
        for c in line.iter().take(h.min(n - 1) + 1) {
            for ch in 0..3 {
                sum[ch] += c[ch];
            }
        }
        for i in 0..n {
            for ch in 0..3 {
                v[at(i)][ch] = sum[ch] / w;
            }
            if i + h + 1 < n {
                for ch in 0..3 {
                    sum[ch] += line[i + h + 1][ch];
                }
            }
            if i >= h {
                for ch in 0..3 {
                    sum[ch] -= line[i - h][ch];
                }
            }
        }
    }
}
