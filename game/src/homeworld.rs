//! The home base as a swarm (Benjamin, 23 Dec 2026: "The home base needs to be a swarm itself ...
//! I'd imagine a swarm, much like the one we have over a planet, but bigger and more complex using
//! the procgen tools we built for orbital production structures as a basis for five main entries").
//!
//! Drawn in the world with the game's own machine painters, over everything (the world under it
//! hidden by the home sky), so it is the same art as the runs:
//! - **the master swarm**: a long lumpy mass of the swarm's own drones (swarmview `Painter`: the
//!   cutters, weavers, darts and lanterns of the band over a planet, three depths), some milling,
//!   some streaming along it in ropes; it grows with the mass the playthrough holds;
//! - **the Hoard**: a stockyard of the storage barges (storage.rs `design`/`paint`, holds packed
//!   with what came home), more of them as the hoard grows, some shuttling to and from the swarm;
//! - **the Stellar Forge** (meta upgrades): a self-contained star in a cage, its stage by the
//!   upgrades bought (an ember to a blue-white sun), energy-ship beetles (eships.rs) siphoning it,
//!   a foundry forging new drones that stream into the swarm;
//! - **the Gateway** (the next target): a drydock holding the next starter vessel, an observatory
//!   on its gantry;
//! - **the Archive** (statistics): spires with arcs jumping between them (the scrolling stat
//!   holograms are drawn over them by home.rs);
//! - **the Evolutionary Accelerator** (the lottery): vats with drones inside, a particle ring,
//!   globes crackling.
//! Each complex hangs off the swarm on cables. The layout is the sketch's (choice.md): the swarm
//! across the middle, the Hoard top left, the Gateway top middle, the Forge top right, the Archive
//! bottom left, the labs bottom right.
//!
//! Three meshes: behind (the star, the swarm's far drones), the still structures (made again only
//! when what they show changes), in front (the moving things). Hovering a complex lights it and
//! dims the rest.
use crate::campaign::{Campaign, Leg};
use crate::home::Work;
use crate::machines::{Metal, lin};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;
use bevy_egui::egui;
use dft_sim::noise::{hash, unit};

pub struct HomeWorldPlugin;

impl Plugin for HomeWorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HomeLayout>().add_systems(Startup, setup).add_systems(PostUpdate, draw);
    }
}

/// The scene's size (m) the window must hold.
const SCENE_W: f64 = 1500.0;
const SCENE_H: f64 = 840.0;
/// Its depths: over everything in the world (effects are at 15, the fog at 8).
const Z_SKY: f32 = 39.0;
const Z_BACK: f32 = 39.5;
const Z_STILL: f32 = 40.0;
const Z_FRONT: f32 = 40.5;

/// The machines are drawn this many times their size in the runs (a cell two metres), so they
/// read at the home view's zoom.
const S: f64 = 2.0;

/// Where the complexes are (scene metres, y up) and what each covers.
const HOARD: (f64, f64) = (-500.0, 235.0);
const GATEWAY: (f64, f64) = (10.0, 255.0);
const FORGE: (f64, f64) = (485.0, 235.0);
const ARCHIVE: (f64, f64) = (-500.0, -245.0);
const LABS: (f64, f64) = (480.0, -255.0);

/// What home.rs needs of the scene: where each complex is on screen (egui points), where the
/// Archive's holograms go, and whether the scene shows.
#[derive(Resource, Default)]
pub struct HomeLayout {
    pub works: Vec<(Work, egui::Rect)>,
    pub archive: Option<egui::Rect>,
    pub shown: bool,
}

#[derive(Resource)]
struct HomeWorld {
    back: Handle<Mesh>,
    still: Handle<Mesh>,
    front: Handle<Mesh>,
    ents: Vec<Entity>,
    sky: Entity,
    sky_img: Handle<Image>,
    sky_made: bool,
    still_key: u64,
    barges: Vec<Barge>,
    barge_key: u64,
}

/// A storage barge's picture (storage.rs), cell by cell.
struct Barge {
    w: usize,
    h: usize,
    px: Vec<u8>,
    lamps: Vec<u8>,
}

fn empty_mesh() -> Mesh {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD);
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3]);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3]);
    m
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>, mut images: ResMut<Assets<Image>>) {
    let mut ents = Vec::new();
    let mut mk = |z: f32| {
        let h = meshes.add(empty_mesh());
        ents.push(commands.spawn((Mesh2d(h.clone()), MeshMaterial2d(materials.add(ColorMaterial::default())), Transform::from_xyz(0.0, 0.0, z), NoFrustumCulling, Visibility::Hidden)).id());
        h
    };
    let (back, still, front) = (mk(Z_BACK), mk(Z_STILL), mk(Z_FRONT));
    let img = Image::new_fill(bevy::render::render_resource::Extent3d { width: 2, height: 2, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, &[4, 4, 6, 255], bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD);
    let sky_img = images.add(img);
    let sky = commands.spawn((Sprite { image: sky_img.clone(), custom_size: Some(Vec2::new(1920.0, 1080.0)), ..default() }, Transform::from_xyz(0.0, 0.0, Z_SKY), Visibility::Hidden)).id();
    commands.insert_resource(HomeWorld { back, still, front, ents, sky, sky_img, sky_made: false, still_key: 0, barges: Vec::new(), barge_key: 0 });
}

/// Blocks onto a mesh, in world metres through the home view.
struct Pen {
    v: crate::view::View,
    pos: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    /// The light on what is drawn now (hover: the complex lit, the rest dimmed).
    k: f32,
}

impl Pen {
    fn new(v: crate::view::View) -> Pen {
        Pen { v, pos: Vec::new(), col: Vec::new(), k: 1.0 }
    }
    /// A block `size` metres a side (at least a pixel), its middle at world (x, y), sRGB colour.
    fn blk(&mut self, x: f64, y: f64, size: f64, c: [f32; 3]) {
        let p = self.v.to_screen(x, y);
        let s = ((size / self.v.mpp) as f32).round().max(1.0);
        let (ax, ay) = ((p.x - 0.5 * s).round(), (p.y - 0.5 * s).round());
        self.quad(ax, ay, ax + s, ay + s, c);
    }
    /// A filled box between world corners.
    #[allow(dead_code)]
    fn rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, c: [f32; 3]) {
        let (a, b) = (self.v.to_screen(x0.min(x1), y0.min(y1)), self.v.to_screen(x0.max(x1), y0.max(y1)));
        self.quad(a.x.round(), a.y.round(), b.x.round().max(a.x.round() + 1.0), b.y.round().max(a.y.round() + 1.0), c);
    }
    fn quad(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: [f32; 3]) {
        let k = self.k;
        let c = lin([(c[0] * k).min(1.0), (c[1] * k).min(1.0), (c[2] * k).min(1.0)]);
        self.pos.extend_from_slice(&[[x0, y0, 0.0], [x1, y0, 0.0], [x1, y1, 0.0], [x0, y0, 0.0], [x1, y1, 0.0], [x0, y1, 0.0]]);
        self.col.extend_from_slice(&[c; 6]);
    }
    /// A line of blocks `w` metres wide from one point to another.
    fn line(&mut self, a: (f64, f64), b: (f64, f64), w: f64, c: [f32; 3]) {
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let n = (len / (self.v.mpp.max(w * 0.7))).ceil().max(1.0) as usize;
        for i in 0..=n {
            let u = i as f64 / n as f64;
            self.blk(a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u, w, c);
        }
    }
    /// A sagging cable from a to b (a catenary's look: down by `sag` metres at its middle).
    fn cable(&mut self, a: (f64, f64), b: (f64, f64), sag: f64, w: f64, c: [f32; 3]) {
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let n = (len / self.v.mpp.max(w * 0.7)).ceil().max(2.0) as usize;
        for i in 0..=n {
            let u = i as f64 / n as f64;
            self.blk(a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u - sag * 4.0 * u * (1.0 - u), w, c);
        }
    }
    /// Light the following blocks by `k` (pass the hover's light).
    fn light(&mut self, k: f32) {
        self.k = k;
    }
}

fn h(seed: u64, a: i64, b: i64, k: u64) -> f64 {
    unit(hash(seed, a, b, k))
}

fn m(metal: Metal, g: f32) -> [f32; 3] {
    metal.rgb(g)
}

fn step(p: &[[f32; 3]], k: usize) -> [f32; 3] {
    p[k.min(p.len() - 1)]
}

fn times(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}

/// The swarm's outline: half its height at x (a long lumpy mass), its middle line.
fn blob(seed: u64, x: f64, scale: f64) -> (f64, f64) {
    let hw = 370.0 * scale;
    let u = x / hw;
    if u.abs() >= 1.0 {
        return (0.0, 0.0);
    }
    // (Its thickness swells and thins 3:1 along it: the director's answer for the band, Q2.)
    let base = (1.0 - u.abs().powf(2.2)).max(0.0).powf(0.6);
    let lump = 0.66 + 0.26 * (x / 97.0 + h(seed, 1, 0, 3) * 6.0).sin() + 0.12 * (x / 37.0 + h(seed, 2, 0, 3) * 6.0).sin() + 0.06 * (x / 13.0).sin();
    let mid = -15.0 + 22.0 * (x / 170.0 + h(seed, 3, 0, 3) * 6.0).sin();
    (135.0 * scale * base * lump.max(0.3), mid)
}

/// The scene's view for a window (w, h) in points.
fn view_for(w: f64, h: f64) -> crate::view::View {
    let mpp = (SCENE_W / w.max(1.0)).max(SCENE_H / h.max(1.0));
    crate::view::View { x: 0.0, y: 0.0, mpp, w, h }
}

/// A complex's box (scene metres) as a rectangle in egui points.
fn to_points(v: &crate::view::View, x0: f64, y0: f64, x1: f64, y1: f64) -> egui::Rect {
    let (a, b) = (v.to_screen(x0, y1), v.to_screen(x1, y0));
    let (cx, cy) = (v.w as f32 * 0.5, v.h as f32 * 0.5);
    egui::Rect::from_min_max(egui::pos2(cx + a.x, cy - a.y), egui::pos2(cx + b.x, cy - b.y))
}

/// Each complex's box in scene metres.
fn boxes() -> [(Work, [f64; 4]); 5] {
    [
        (Work::Hoard, [HOARD.0 - 190.0, HOARD.1 - 80.0, HOARD.0 + 190.0, HOARD.1 + 90.0]),
        (Work::Survey, [GATEWAY.0 - 110.0, GATEWAY.1 - 95.0, GATEWAY.0 + 110.0, GATEWAY.1 + 150.0]),
        (Work::Forge, [FORGE.0 - 170.0, FORGE.1 - 120.0, FORGE.0 + 170.0, FORGE.1 + 140.0]),
        (Work::Archive, [ARCHIVE.0 - 170.0, ARCHIVE.1 - 130.0, ARCHIVE.0 + 170.0, ARCHIVE.1 + 170.0]),
        (Work::Wheel, [LABS.0 - 190.0, LABS.1 - 120.0, LABS.0 + 190.0, LABS.1 + 140.0]),
    ]
}

/// Whether the scene shows: at home, and over the ends of the trips (it comes in under the trip
/// home's last 1.2 s, and the trip out leaves from it).
fn showing(c: &Campaign, now: f64) -> bool {
    if !c.on {
        return false;
    }
    match c.leg {
        Leg::Home => true,
        Leg::Trip => c.trip.as_ref().is_some_and(|t| {
            let el = now - t.t0;
            let dur = c.spec.as_ref().map_or(8.0, |s| s.trip_s);
            if t.home { el > dur - 1.3 } else { el < 0.8 }
        }),
        Leg::Play => false,
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    c: Res<Campaign>,
    mut cost: Local<(f64, u32)>,
    art: Res<crate::home::HomeArt>,
    mut hw: ResMut<HomeWorld>,
    mut layout: ResMut<HomeLayout>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut vis: Query<&mut Visibility>,
    mut sprites: Query<&mut Sprite>,
    view: Res<crate::view::View>,
    time: Res<Time<Real>>,
    lights: Res<crate::lights::Lights>,
) {
    let now = time.elapsed_secs_f64();
    let t0 = std::time::Instant::now();
    let show = showing(&c, now);
    layout.shown = show;
    let want = if show { Visibility::Visible } else { Visibility::Hidden };
    for e in hw.ents.clone().into_iter().chain(std::iter::once(hw.sky)) {
        if let Ok(mut v) = vis.get_mut(e)
            && *v != want
        {
            *v = want;
        }
    }
    if !show {
        return;
    }
    let v = view_for(view.w, view.h);
    let seed = c.master.seed;
    let lc = lights.rgb();
    // The home sky behind it all, once it is made.
    if !hw.sky_made
        && let Some(sky) = c.sky.lock().unwrap().clone()
    {
        let (tw, th) = (960usize, 540usize);
        let (ax, ay) = crate::galaxy::view_start(crate::galaxy::HOME_GALAXY, seed);
        let mut px = vec![0u8; tw * th * 4];
        for y in 0..th {
            for x in 0..tw {
                let i = ((ax as i64 - tw as i64 / 2 + x as i64).rem_euclid(crate::galaxy::W as i64)) as usize;
                let j = ((ay as i64 - th as i64 / 2 + y as i64).clamp(0, crate::galaxy::H as i64 - 1)) as usize;
                let k = (j * crate::galaxy::W + i) * 4;
                let o = (y * tw + x) * 4;
                for q in 0..3 {
                    px[o + q] = (sky[k + q] as f32 * 0.34) as u8;
                }
                px[o + 3] = 255;
            }
        }
        let mut img = Image::new(bevy::render::render_resource::Extent3d { width: tw as u32, height: th as u32, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, px, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD);
        img.sampler = bevy::image::ImageSampler::nearest();
        let _ = images.insert(&hw.sky_img, img);
        hw.sky_made = true;
    }
    if let Ok(mut sp) = sprites.get_mut(hw.sky) {
        let size = Vec2::new(v.w as f32, v.h as f32);
        if sp.custom_size != Some(size) {
            sp.custom_size = Some(size);
        }
    }
    // Where each complex is, for home.rs's hover and clicks.
    layout.works = boxes().iter().map(|(w, b)| (*w, to_points(&v, b[0], b[1], b[2], b[3]))).collect();
    layout.archive = Some(to_points(&v, ARCHIVE.0 - 175.0, ARCHIVE.1 + 125.0, ARCHIVE.0 + 175.0, ARCHIVE.1 + 175.0));
    let hover = art.hover;
    let lit = |w: Work| -> f32 {
        match hover {
            Some(x) if x == w => 1.3,
            Some(_) => 0.7,
            None => 1.0,
        }
    };
    let dim_swarm = if hover.is_some() { 0.7 } else { 1.0 };
    let mass = c.master.city_kg().max(1.0);
    let scale = (0.85 + 0.08 * (mass / 1e8).max(1.0).log10()).clamp(0.85, 1.35);
    let forge_levels: u32 = c.master.levels.values().sum();
    let stage = (forge_levels as usize / 2).min(4);
    // The barges' pictures, made again when the hoard's make-up changes.
    let hold = c.master.mass_kg();
    let n_barges = (3.0 + 2.5 * (hold / 1e8).max(1.0).log10()).clamp(3.0, 12.0) as usize;
    let bkey = hash(seed, n_barges as i64, c.master.run.len() as i64, 0xBA5);
    if hw.barge_key != bkey || hw.barges.is_empty() {
        let mut mix: Vec<([u8; 3], f64)> = Vec::new();
        {
            let mats = dft_sim::materials::MaterialTable::load(&crate::data_dir().join("materials.toml").to_string_lossy()).ok();
            let mut held: Vec<(&String, &f64)> = c.master.hold.iter().collect();
            held.sort_by(|a, b| b.1.total_cmp(a.1));
            for (name, kg) in held.iter().take(5) {
                let col = mats.as_ref().and_then(|m| m.id(name).ok().map(|i| m.get(i).colour)).unwrap_or([110, 100, 90]);
                mix.push((col, **kg));
            }
        }
        if mix.is_empty() {
            mix.push(([96, 88, 80], 1.0));
        }
        let total: f64 = mix.iter().map(|x| x.1).sum();
        hw.barges = (0..n_barges + 4)
            .map(|i| {
                let cap = crate::machines::KG_PER_HOLD_CELL * (250.0 + 400.0 * h(seed, i as i64, 0, 0xB1));
                let d = crate::storage::design(cap, hash(seed, i as i64, 7, 0xB2));
                let ore: Vec<[u8; 3]> = (0..d.w * d.h)
                    .map(|q| {
                        let u = h(seed, (q / 3) as i64, i as i64, 0xB3) * total;
                        let mut acc = 0.0;
                        for (cc, kg) in &mix {
                            acc += kg;
                            if u < acc {
                                return *cc;
                            }
                        }
                        mix[0].0
                    })
                    .collect();
                let (px, lamps) = crate::storage::paint(&d, &ore);
                Barge { w: d.w, h: d.h, px, lamps }
            })
            .collect();
        hw.barge_key = bkey;
        hw.still_key = 0;
    }
    // ---- The still structures (made again only when what they show changes).
    let skey = hash(seed, (v.w as i64) << 16 | v.h as i64, hover.map_or(0, |w| w as i64 + 1), hash(bkey, stage as i64, (scale * 1000.0) as i64, 0x5717));
    if hw.still_key != skey {
        let mut p = Pen::new(v);
        still(&mut p, seed, scale, stage, &hw.barges, n_barges, &lit, dim_swarm);
        set_mesh(&mut meshes, &hw.still, p.pos, p.col);
        hw.still_key = skey;
    }
    // ---- Behind: the star, the swarm's far drones.
    let mut back = Pen::new(v);
    back.light(lit(Work::Forge));
    star(&mut back, seed, stage, now);
    // (The drones drawn at the machines' scale: a view at half the metres a pixel, every place in
    // it halved.)
    let pv = crate::view::View { mpp: v.mpp / S, ..v };
    let painter = {
        let mut pt = crate::swarmview::Painter::new(&pv, now, lc, seed);
        pt.light = None;
        pt
    };
    // The swarm's body behind its drones: a dark mass, ragged at its edge, so it reads as one thing.
    back.light(dim_swarm);
    let hwid = 370.0 * scale;
    let mut x = -hwid;
    while x < hwid {
        let (half, mid) = blob(seed, x, scale);
        let mut y = -half * 0.7;
        while y < half * 0.7 {
            let edge = 1.0 - (y / (half * 0.7)).abs();
            if h(seed, (x / 5.0) as i64, (y / 5.0) as i64, 0x5AB) < edge * 1.6 {
                let g = h(seed, (x / 5.0) as i64, (y / 5.0) as i64, 0x5AC) as f32;
                back.blk(x, mid + y, 5.0, times(m(Metal::Dark, g), 0.8 + 0.3 * edge as f32));
            }
            y += 5.0;
        }
        x += 5.0;
    }
    let mut members = 0usize;
    let n_drones = (7000.0 + 2500.0 * (mass / 1e8).max(1.0).log10()).min(14000.0) as u64;
    swarm(&painter, &mut back, &mut members, seed, scale, now, n_drones, 0, dim_swarm);
    set_mesh(&mut meshes, &hw.back, back.pos, back.col);
    // ---- In front: the near drones, the moving machines, the sparks and arcs.
    let mut front = Pen::new(v);
    swarm(&painter, &mut front, &mut members, seed, scale, now, n_drones, 1, dim_swarm);
    moving(&mut front, &painter, &mut members, seed, scale, now, stage, &hw.barges, n_barges, &lit, lc, &art);
    let quads = front.pos.len() / 6;
    set_mesh(&mut meshes, &hw.front, front.pos, front.col);
    // (DFT_TRIPDBG=1: what drawing the home base costs a frame, every two seconds.)
    if dft_sim::flag!("DFT_TRIPDBG") {
        cost.0 += t0.elapsed().as_secs_f64() * 1000.0;
        cost.1 += 1;
        if cost.1 >= 120 {
            eprintln!("home base {:.2} ms a frame (front {quads} blocks)", cost.0 / cost.1 as f64);
            *cost = (0.0, 0);
        }
    }
}

fn set_mesh(meshes: &mut Assets<Mesh>, h: &Handle<Mesh>, mut pos: Vec<[f32; 3]>, mut col: Vec<[f32; 4]>) {
    if pos.is_empty() {
        pos = vec![[0.0; 3]; 3];
        col = vec![[0.0; 4]; 3];
    }
    if let Some(mut mesh) = meshes.get_mut(h) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    }
}

/// The swarm's drones: far ones (`part` 0) behind the structures, the rest (1) in front. Each a
/// formula of its number: a home place in the mass, milling round it, or a rope streaming along it.
#[allow(clippy::too_many_arguments)]
fn swarm(pt: &crate::swarmview::Painter, pen: &mut Pen, members: &mut usize, seed: u64, scale: f64, now: f64, n: u64, part: u8, dim: f32) {
    use rayon::prelude::*;
    let hw = 360.0 * scale;
    let _ = members;
    // (In chunks over the game's threads: one thread took 4 ms a frame.)
    let chunk = 1024u64;
    let parts: Vec<(Vec<[f32; 3]>, Vec<[f32; 4]>)> = (0..n.div_ceil(chunk))
        .into_par_iter()
        .map(|c| {
            let (mut pos, mut col) = (Vec::new(), Vec::new());
            let mut mem = usize::MAX / 2;
            for k in c * chunk..((c + 1) * chunk).min(n) {
                let layer = if k % 10 < 4 { 0 } else if k % 10 < 8 { 1 } else { 2 };
                if (layer == 0) != (part == 0) {
                    continue;
                }
                let r = |s: u64| h(seed, k as i64, s as i64, 0x5A2);
                let kind = if r(1) < 0.07 { 3 } else if r(1) < 0.22 { 2 } else if r(1) < 0.4 { 1 } else { 0 };
                let rope = r(2) < 0.3;
                let (x, y, dir) = if rope {
                    // Streaming along the mass in lanes, wrapping at its ends.
                    let lane = r(3) * 2.0 - 1.0;
                    let speed = (14.0 + 18.0 * r(4)) * if lane > 0.0 { 1.0 } else { -1.0 };
                    let span = 2.0 * hw * 0.92;
                    let x = ((r(5) * span + speed * now).rem_euclid(span)) - span / 2.0;
                    let (half, mid) = blob(seed, x, scale);
                    let y = mid + lane * half * 0.8 + 3.0 * (now * 0.9 + k as f64 * 0.3).sin();
                    (x, y, (speed.signum(), 0.1 * (now + k as f64).cos()))
                } else {
                    // Milling round a home place inside the mass.
                    let x0 = (r(6) * 2.0 - 1.0) * hw * 0.97;
                    let (half, mid) = blob(seed, x0, scale);
                    // (Denser toward its middle line, thinning to nothing at its edges in clumps.)
                    let v = r(7) * 2.0 - 1.0;
                    let vv = v.signum() * v.abs().powf(0.8);
                    let clump = h(seed, (x0 / 6.0) as i64, (vv * 8.0) as i64, 0x5A9);
                    if vv.abs() > 0.65 && clump < 0.5 {
                        continue;
                    }
                    let y0 = mid + vv * half;
                    let rad = 3.0 + 8.0 * r(8);
                    let w = (0.3 + 0.6 * r(9)) * if r(10) < 0.5 { 1.0 } else { -1.0 };
                    let a = now * w + r(11) * std::f64::consts::TAU;
                    (x0 + rad * a.cos(), y0 + rad * 0.6 * a.sin(), (-a.sin() * w.signum(), a.cos() * w.signum()))
                };
                pt.paint(&mut pos, &mut col, &mut mem, k, kind, layer, x / S, y / S, dir);
            }
            (pos, col)
        })
        .collect();
    let start = pen.col.len();
    for (p, c) in parts {
        pen.pos.extend(p);
        pen.col.extend(c);
    }
    if dim < 1.0 {
        for c in &mut pen.col[start..] {
            for q in 0..3 {
                c[q] *= dim * dim;
            }
        }
    }
}

/// A barge's picture laid at world (x, y) (its middle), a cell a metre.
fn barge(pen: &mut Pen, b: &Barge, x: f64, y: f64, flip: bool, lamp: f32, lc: [f32; 3]) {
    let cell = S;
    for j in 0..b.h {
        for i in 0..b.w {
            let q = (j * b.w + i) * 4;
            let ii = if flip { b.w - 1 - i } else { i };
            let (wx, wy) = (x + (ii as f64 - b.w as f64 / 2.0) * cell, y + (b.h as f64 / 2.0 - j as f64) * cell);
            if b.lamps[q + 3] > 0 {
                pen.blk(wx, wy, cell, times(lc, lamp));
            } else if b.px[q + 3] > 0 {
                pen.blk(wx, wy, cell, [b.px[q] as f32 / 255.0, b.px[q + 1] as f32 / 255.0, b.px[q + 2] as f32 / 255.0]);
            }
        }
    }
}

/// A girder: two rails and their bracing, of machine metal (the yard's and dock's frames).
fn girder(pen: &mut Pen, a: (f64, f64), b: (f64, f64), depth: f64, seed: u64) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (nx, ny) = (-dy / len * depth / 2.0, dx / len * depth / 2.0);
    pen.line((a.0 + nx, a.1 + ny), (b.0 + nx, b.1 + ny), 4.0, m(Metal::Strut, 0.6));
    pen.line((a.0 - nx, a.1 - ny), (b.0 - nx, b.1 - ny), 4.0, m(Metal::Armour, 0.4));
    let n = (len / (depth * 1.2)).ceil() as usize;
    for i in 0..n {
        let u0 = i as f64 / n as f64;
        let u1 = (i + 1) as f64 / n as f64;
        let p0 = (a.0 + dx * u0 + nx, a.1 + dy * u0 + ny);
        let p1 = (a.0 + dx * u1 - nx, a.1 + dy * u1 - ny);
        pen.line(p0, p1, 2.0, m(Metal::Sinew, h(seed, i as i64, 0, 0x61) as f32));
        pen.blk(p0.0, p0.1, 5.0, m(Metal::Bone, 0.5));
    }
}

/// The still structures.
#[allow(clippy::too_many_arguments)]
fn still(p: &mut Pen, seed: u64, scale: f64, stage: usize, barges: &[Barge], n_barges: usize, lit: &dyn Fn(Work) -> f32, dim_swarm: f32) {
    let swarm_edge = |x: f64| -> (f64, f64) {
        let (half, mid) = blob(seed, x, scale);
        (x, mid + half)
    };
    let swarm_low = |x: f64| -> (f64, f64) {
        let (half, mid) = blob(seed, x, scale);
        (x, mid - half)
    };
    // Cables from the swarm to every complex: the swarm holds them.
    p.light(dim_swarm);
    for (k, (from, to)) in [(swarm_edge(-250.0), (HOARD.0 + 120.0, HOARD.1 - 60.0)), (swarm_edge(-150.0), (HOARD.0 + 170.0, HOARD.1 - 30.0)), (swarm_edge(-30.0), (GATEWAY.0 - 40.0, GATEWAY.1 - 90.0)), (swarm_edge(50.0), (GATEWAY.0 + 40.0, GATEWAY.1 - 90.0)), (swarm_edge(230.0), (FORGE.0 - 120.0, FORGE.1 - 80.0)), (swarm_low(-260.0), (ARCHIVE.0 + 100.0, ARCHIVE.1 - 70.0)), (swarm_low(-180.0), (ARCHIVE.0 + 150.0, ARCHIVE.1 - 60.0)), (swarm_low(220.0), (LABS.0 - 120.0, LABS.1 - 60.0)), (swarm_low(300.0), (LABS.0 - 60.0, LABS.1 - 70.0))].into_iter().enumerate() {
        let sag = 12.0 + 10.0 * h(seed, k as i64, 0, 0xCA);
        p.cable(from, to, if to.1 > from.1 { -sag } else { sag }, 4.0, m(Metal::Sinew, 0.4));
        p.cable(from, to, if to.1 > from.1 { -sag * 0.6 } else { sag * 0.6 }, 2.0, m(Metal::Sinew, 0.8));
    }
    // ---- The Hoard: a stockyard of barges in bays between girders.
    p.light(lit(Work::Hoard));
    let (hx, hy) = HOARD;
    girder(p, (hx - 200.0, hy + 85.0), (hx + 200.0, hy + 85.0), 14.0, seed);
    girder(p, (hx - 200.0, hy - 75.0), (hx + 200.0, hy - 75.0), 14.0, seed ^ 1);
    girder(p, (hx - 200.0, hy + 5.0), (hx + 200.0, hy + 5.0), 8.0, seed ^ 2);
    for k in 0..4 {
        let x = hx - 200.0 + k as f64 * 133.3;
        girder(p, (x, hy - 75.0), (x, hy + 85.0), 10.0, seed ^ (k as u64 + 7));
    }
    // Parked barges in its bays, as many as the hoard holds (two to a bay when it is full).
    let parked = n_barges.min(barges.len());
    for i in 0..parked {
        let col = i % 3;
        let row = (i / 3) % 2;
        let layer = i / 6;
        let x = hx - 133.3 + col as f64 * 133.3 + layer as f64 * 14.0;
        let y = hy + 45.0 - row as f64 * 80.0 - layer as f64 * 10.0;
        barge(p, &barges[i], x, y, i % 2 == 1, 0.0, [0.0; 3]);
    }
    // ---- The Gateway: a drydock and its observatory.
    p.light(lit(Work::Survey));
    let (gx, gy) = GATEWAY;
    for side in [-1.0f64, 1.0] {
        let x = gx + side * 90.0;
        girder(p, (x, gy - 80.0), (x, gy + 70.0), 14.0, seed ^ 0x6A7E);
        // Cradle arms reaching in.
        for k in 0..3 {
            let y = gy - 40.0 + k as f64 * 40.0;
            p.line((x, y), (x - side * 24.0, y - 6.0), 5.0, m(Metal::Armour, 0.5));
            p.blk(x - side * 24.0, y - 6.0, 6.0, m(Metal::Bone, 0.6));
        }
    }
    girder(p, (gx - 100.0, gy + 72.0), (gx + 100.0, gy + 72.0), 12.0, seed ^ 0x6A7F);
    // The observatory on the gantry: a dish, a long telescope, masts.
    for k in 0..14 {
        let a = std::f64::consts::PI * (0.15 + 0.7 * k as f64 / 13.0);
        let (cx, cy, r) = (gx - 30.0, gy + 100.0, 22.0);
        p.blk(cx + a.cos() * r, cy - a.sin() * r * 0.55 + 12.0, 4.0, m(Metal::Light, 0.4));
    }
    p.line((gx - 30.0, gy + 76.0), (gx - 30.0, gy + 98.0), 3.0, m(Metal::Strut, 0.5));
    p.line((gx + 20.0, gy + 78.0), (gx + 75.0, gy + 132.0), 6.0, m(Metal::Armour, 0.6));
    p.line((gx + 20.0, gy + 78.0), (gx + 75.0, gy + 132.0), 2.0, m(Metal::Bone, 0.5));
    for k in 0..3 {
        let x = gx - 70.0 + k as f64 * 12.0;
        p.line((x, gy + 76.0), (x, gy + 110.0 + 10.0 * k as f64), 1.0, m(Metal::Strut, 0.7));
    }
    // ---- The Stellar Forge: the cage round the star, the foundry under it.
    p.light(lit(Work::Forge));
    let (fx, fy) = FORGE;
    let sr = star_radius(stage);
    let cr = sr * 1.5 + 14.0;
    for seg in 0..8 {
        let a0 = seg as f64 / 8.0 * std::f64::consts::TAU + 0.12;
        let a1 = a0 + std::f64::consts::TAU / 8.0 * 0.72;
        let n = 24;
        for i in 0..=n {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            let (x, y) = (fx + a.cos() * cr, fy + a.sin() * cr);
            p.blk(x, y, 8.0, m(Metal::Armour, h(seed, seg, i, 0xF0) as f32));
            p.blk(x - a.cos() * 4.0, y - a.sin() * 4.0, 4.0, m(Metal::Strut, 0.3));
            if i % 6 == 0 {
                p.blk(x + a.cos() * 6.0, y + a.sin() * 6.0, 6.0, m(Metal::Bone, 0.5));
            }
        }
        // Struts holding the cage to its frame.
        let am = (a0 + a1) / 2.0;
        p.line((fx + am.cos() * cr, fy + am.sin() * cr), (fx + am.cos() * (cr + 22.0), fy + am.sin() * (cr + 22.0)), 2.0, m(Metal::Strut, 0.5));
    }
    // The foundry: one of the swarm's own hulls (a barge design) below-left of the star, its maw
    // toward the swarm.
    let (ox, oy) = (fx - 130.0, fy - 95.0);
    if let Some(b) = barges.get(barges.len().saturating_sub(2)) {
        barge(p, b, ox, oy, true, 0.0, [0.0; 3]);
    }
    // ---- The Archive: a platform and its spires.
    p.light(lit(Work::Archive));
    let (ax, ay) = ARCHIVE;
    for i in 0..60 {
        for j in 0..4 {
            p.blk(ax - 170.0 + i as f64 * 5.7, ay - 100.0 - j as f64 * 4.0, 5.0, m(if j == 0 { Metal::Bone } else { Metal::Armour }, h(seed, i, j, 0xA1) as f32));
        }
    }
    for s in 0..6 {
        let x = ax - 140.0 + s as f64 * 56.0;
        let top = ay - 100.0 + 120.0 + 90.0 * h(seed, s, 0, 0xA2);
        let n = ((top - (ay - 100.0)) / 3.0) as usize;
        for i in 0..n {
            let y = ay - 100.0 + i as f64 * 3.0;
            let t = i as f64 / n as f64;
            let wdt = 18.0 * (1.0 - t) + 4.0;
            let rib = i % 7 == 0;
            for q in -((wdt / 3.0) as i64)..=((wdt / 3.0) as i64) {
                let metal = if rib { Metal::Bone } else if q == 0 { Metal::Strut } else { Metal::Armour };
                p.blk(x + q as f64 * 3.0, y, 3.0, m(metal, h(seed, s, i as i64 * 10 + q, 0xA3) as f32));
            }
        }
    }
    // ---- The Evolutionary Accelerator: a platform, vat frames, the ring, globe shells.
    p.light(lit(Work::Wheel));
    let (lx, ly) = LABS;
    for i in 0..66 {
        for j in 0..4 {
            p.blk(lx - 185.0 + i as f64 * 5.7, ly - 95.0 - j as f64 * 4.0, 5.0, m(if j == 0 { Metal::Bone } else { Metal::Armour }, h(seed, i, j, 0x1A) as f32));
        }
    }
    for vat in 0..3 {
        let x = lx - 140.0 + vat as f64 * 50.0;
        let (w, ht) = (36.0, 80.0 + 14.0 * vat as f64);
        // Frame: posts and rings, brass caps.
        for side in [-1.0, 1.0] {
            p.line((x + side * w / 2.0, ly - 92.0), (x + side * w / 2.0, ly - 92.0 + ht), 3.0, m(Metal::Strut, 0.5));
        }
        for k in 0..3 {
            let y = ly - 92.0 + k as f64 * ht / 2.0;
            p.line((x - w / 2.0 - 2.0, y), (x + w / 2.0 + 2.0, y), 4.0, step(&crate::parts::BRASS, 1 + k % 2));
        }
    }
    // The ring: an accelerator seen edge on, a flat ellipse of plates.
    let (rx, ry) = (lx + 95.0, ly - 40.0);
    for i in 0..90 {
        let a = i as f64 / 90.0 * std::f64::consts::TAU;
        p.blk(rx + a.cos() * 72.0, ry + a.sin() * 22.0, 8.0, m(if i % 9 == 0 { Metal::Bone } else { Metal::Armour }, h(seed, i, 0, 0x1B) as f32));
    }
    p.line((rx, ly - 92.0), (rx, ry - 22.0), 4.0, m(Metal::Strut, 0.5));
    // Globes: glass shells on stems.
    for g in 0..2 {
        let (cx, cy) = (lx + 40.0 + g as f64 * 60.0, ly + 70.0 + 20.0 * g as f64);
        p.line((cx, ly - 92.0), (cx, cy - 18.0), 3.0, m(Metal::Strut, 0.6));
        for i in 0..40 {
            let a = i as f64 / 40.0 * std::f64::consts::TAU;
            p.blk(cx + a.cos() * 18.0, cy + a.sin() * 18.0, 2.0, step(&crate::parts::VERDI, 2));
        }
    }
}

fn star_radius(stage: usize) -> f64 {
    [50.0, 60.0, 70.0, 80.0, 92.0][stage.min(4)]
}

/// The Forge's star: a churning disc, hotter and bigger by stage, prominences looping off it.
fn star(p: &mut Pen, seed: u64, stage: usize, now: f64) {
    let (fx, fy) = FORGE;
    let r = star_radius(stage);
    let fire = crate::energy_art::FIRE.0;
    let ion = crate::energy_art::ION.0;
    // (Each stage hotter: an ember, orange, yellow, white, blue-white.)
    let shift = [3usize, 2, 1, 0, 0][stage.min(4)];
    let bs = 3.0;
    let n = (r / bs) as i64;
    for j in -n..=n {
        for i in -n..=n {
            let (x, y) = (i as f64 * bs, j as f64 * bs);
            let d = (x * x + y * y).sqrt() / r;
            let churn = 0.12 * ((x / 9.0 + now * 0.7).sin() * (y / 11.0 - now * 0.5).cos()) + 0.06 * h(seed, i + (now * 3.0) as i64, j, 0x57) - 0.03;
            if d + churn * 0.4 > 1.0 {
                continue;
            }
            let heat = (d + churn).clamp(0.0, 1.0);
            let k = shift + (heat * 3.5) as usize;
            let c = if stage == 4 && heat < 0.4 { ion[(heat * 4.0) as usize] } else { fire[k.min(fire.len() - 1)] };
            p.blk(fx + x, fy + y, bs, c);
        }
    }
    // Prominences: arcs of fire looping off the limb, rising and falling.
    for q in 0..4 {
        let a0 = h(seed, q, 0, 0x58) * std::f64::consts::TAU + now * 0.05;
        let life = ((now / (3.0 + 2.0 * h(seed, q, 1, 0x58)) + h(seed, q, 2, 0x58)) % 1.0) * std::f64::consts::PI;
        let tall = r * (0.25 + 0.4 * life.sin());
        for i in 0..18 {
            let u = i as f64 / 17.0;
            let a = a0 + (u - 0.5) * 0.5;
            let rr = r + tall * (u * std::f64::consts::PI).sin();
            p.blk(fx + a.cos() * rr, fy + a.sin() * rr, 2.5, fire[(shift + 2 + (u * 2.0) as usize).min(fire.len() - 1)]);
        }
    }
}

/// The moving things: the drydock's vessel and sparks, the barges shuttling, the beetles and their
/// plasma, the new drones, the arcs, the experiments, the homecoming.
#[allow(clippy::too_many_arguments)]
fn moving(p: &mut Pen, pt: &crate::swarmview::Painter, members: &mut usize, seed: u64, scale: f64, now: f64, stage: usize, barges: &[Barge], n_barges: usize, lit: &dyn Fn(Work) -> f32, lc: [f32; 3], art: &crate::home::HomeArt) {
    let fire = crate::energy_art::FIRE.0;
    let ion = crate::energy_art::ION.0;
    let plasma = crate::energy_art::PLASMA.0;
    let scr = crate::machines::Screen { mpp: p.v.mpp / S, w: p.v.w as f32, h: p.v.h as f32 };
    let scr_ship = crate::machines::Screen { mpp: p.v.mpp / 1.25, w: p.v.w as f32, h: p.v.h as f32 };
    // ---- The Hoard: barges shuttling between the yard and the swarm, couriers between.
    p.light(lit(Work::Hoard));
    let (hx, hy) = HOARD;
    for k in 0..3usize {
        let b = &barges[(n_barges + k).min(barges.len() - 1)];
        let period = 22.0 + 7.0 * k as f64;
        let u = ((now / period + k as f64 * 0.37) % 1.0) * 2.0;
        let (tri, out) = if u < 1.0 { (u, true) } else { (2.0 - u, false) };
        let e = tri * tri * (3.0 - 2.0 * tri);
        let (half, mid) = blob(seed, -230.0 + 50.0 * k as f64, scale);
        let a = (hx + 60.0 + 40.0 * k as f64, hy - 110.0 - 20.0 * k as f64);
        let bpt = (-230.0 + 50.0 * k as f64, mid + half + 25.0);
        let (x, y) = (a.0 + (bpt.0 - a.0) * e, a.1 + (bpt.1 - a.1) * e - 18.0 * (e * (1.0 - e) * 4.0));
        barge(p, b, x, y, !out, crate::lights::Lights::glimmer(now, k as u64), lc);
    }
    for i in 0..10u64 {
        let u = ((now / (6.0 + 3.0 * h(seed, i as i64, 0, 0xC0)) + h(seed, i as i64, 1, 0xC0)) % 1.0) as f64;
        let from = (hx + 100.0 + 60.0 * h(seed, i as i64, 2, 0xC0), hy - 60.0);
        let (half, mid) = blob(seed, -260.0 + 120.0 * h(seed, i as i64, 3, 0xC0), scale);
        let to = (-260.0 + 120.0 * h(seed, i as i64, 3, 0xC0), mid + half);
        let (x, y) = (from.0 + (to.0 - from.0) * u, from.1 + (to.1 - from.1) * u);
        let sp = p.v.to_screen(x, y);
        crate::machines::draw_courier(&scr, sp, i as u32, ((to.0 - from.0) as f32, (to.1 - from.1) as f32), lc, 1.0, &mut p.pos, &mut p.col);
    }
    // ---- The Gateway: the next vessel in its cradle, sparks, the masts' lamps, the scope's glint.
    p.light(lit(Work::Survey));
    let (gx, gy) = GATEWAY;
    let vessel = &barges[barges.len() - 1];
    barge(p, vessel, gx, gy - 5.0 + 1.5 * (now * 0.6).sin(), false, crate::lights::Lights::glimmer(now, 99), lc);
    // A seed swarm milling round it.
    for k in 0..160u64 {
        let a = now * (0.4 + 0.3 * h(seed, k as i64, 0, 0x6B)) + h(seed, k as i64, 1, 0x6B) * std::f64::consts::TAU;
        let rr = 30.0 + 22.0 * h(seed, k as i64, 2, 0x6B);
        pt.paint(&mut p.pos, &mut p.col, members, 900_000 + k, if k % 9 == 0 { 3 } else { 0 }, 2, (gx + a.cos() * rr * 1.4) / S, (gy - 5.0 + a.sin() * rr * 0.7) / S, (-a.sin(), a.cos()));
    }
    for s in 0..5 {
        let t = now * 8.0 + s as f64 * 1.7;
        if (t as i64 + s) % 3 == 0 {
            let (x, y) = (gx - 40.0 + 80.0 * h(seed, t as i64, s, 0x6C), gy - 30.0 + 50.0 * h(seed, t as i64, s + 9, 0x6C));
            for q in 0..3 {
                p.blk(x + q as f64 * 1.5, y + q as f64 * 1.2, 1.5, fire[q as usize]);
            }
        }
    }
    for k in 0..3 {
        let x = gx - 70.0 + k as f64 * 12.0;
        let on = ((now * 0.8 + k as f64 * 0.33) % 1.0) < 0.15;
        p.blk(x, gy + 111.0 + 10.0 * k as f64, 2.5, if on { times(lc, 1.0) } else { times(lc, 0.25) });
    }
    p.blk(gx + 77.0, gy + 134.0, 3.0, ion[1 + ((now * 2.0) as usize % 2)]);
    // ---- The Stellar Forge: beetles siphoning the star, the plasma running to them, new drones.
    p.light(lit(Work::Forge));
    let (fx, fy) = FORGE;
    let sr = star_radius(stage);
    let cr = sr * 1.5 + 14.0;
    let ships = [(std::f64::consts::PI * 0.9, 1u64), (std::f64::consts::PI * 0.15, 2), (-std::f64::consts::PI * 0.42, 3)];
    crate::eships::allow_designs(3);
    for (a, id) in ships {
        let d = cr + 60.0;
        let (sx, sy) = (fx + a.cos() * d, fy + a.sin() * d);
        // The plasma running out to its intake, in pulses.
        let n = 22;
        for i in 0..n {
            let u = i as f64 / n as f64;
            let pulse = ((u * 3.0 - now * 1.4 + id as f64).rem_euclid(1.0) < 0.35) as usize;
            let rr = sr + (d - sr - 20.0) * u;
            p.blk(fx + a.cos() * rr, fy + a.sin() * rr, 2.0, plasma[(3 - pulse * 2).min(plasma.len() - 1)]);
        }
        let look = beetle_look(now, lc);
        let spos = p.v.to_screen(sx, sy);
        let kit = (hash(seed, id as i64, 0, 0xEE) % 11) as usize;
        let k0 = p.col.len();
        crate::eships::draw_still(&scr_ship, spos, hash(seed, id as i64, 1, 0xEF), 3, 5, kit, &look, now + id as f64 * 3.0, None, &mut p.pos, &mut p.col);
        let kk = p.k;
        if kk != 1.0 {
            for c in &mut p.col[k0..] {
                for q in 0..3 {
                    c[q] *= kk * kk;
                }
            }
        }
    }
    // New drones forged, streaming from the foundry's maw into the swarm.
    let (ox, oy) = (fx - 130.0 - barges.get(barges.len().saturating_sub(2)).map_or(30.0, |b| b.w as f64 * S / 2.0), fy - 95.0);
    for k in 0..40u64 {
        let u = ((now / 9.0 + h(seed, k as i64, 0, 0xF5)) % 1.0) as f64;
        let (half, mid) = blob(seed, 250.0, scale);
        let to = (230.0 + 40.0 * h(seed, k as i64, 1, 0xF5), mid + half * 0.6);
        let (x, y) = (ox + (to.0 - ox) * u, oy + (to.1 - oy) * u + 20.0 * (u * std::f64::consts::PI).sin() + 6.0 * h(seed, k as i64, 2, 0xF5));
        pt.paint(&mut p.pos, &mut p.col, members, 800_000 + k, if k % 4 == 0 { 2 } else { 0 }, 2, x / S, y / S, ((to.0 - ox).signum(), 0.2));
    }
    // The foundry's maw glowing, sparks.
    for j in 0..4 {
        p.blk(ox - 2.0, oy - 6.0 + j as f64 * 3.0, 3.0, fire[1 + ((now * 6.0) as usize + j) % 3]);
    }
    // ---- The Archive: arcs jumping between the spire tips.
    p.light(lit(Work::Archive));
    let (ax, ay) = ARCHIVE;
    let tick = (now * 9.0) as i64;
    let tip = |s: i64| -> (f64, f64) { (ax - 140.0 + s as f64 * 56.0, ay - 100.0 + 120.0 + 90.0 * h(seed, s, 0, 0xA2)) };
    for arc in 0..2 {
        let s = (h(seed, tick, arc, 0xA5) * 5.0) as i64;
        let (a, b) = (tip(s), tip(s + 1));
        let n = 14;
        let mut prev = a;
        for i in 1..=n {
            let u = i as f64 / n as f64;
            let jitter = if i < n { (h(seed, tick, i * 7 + arc * 31, 0xA6) - 0.5) * 18.0 } else { 0.0 };
            let pnt = (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u + jitter + 10.0 * (u * std::f64::consts::PI).sin());
            p.line(prev, pnt, 2.0, ion[(1 + (i % 2) as usize).min(ion.len() - 1)]);
            prev = pnt;
        }
    }
    for s in 0..6 {
        let (x, y) = tip(s);
        p.blk(x, y + 2.0, 4.0, ion[if (tick + s) % 4 == 0 { 0 } else { 2 }]);
    }
    // ---- The Evolutionary Accelerator: fluid and specimens in the vats, the ring's pulse, the globes.
    p.light(lit(Work::Wheel));
    let (lx, ly) = LABS;
    let fluids = [crate::parts::VERDI[1], plasma[3], ion[2]];
    for vat in 0..3usize {
        let x = lx - 140.0 + vat as f64 * 50.0;
        let (w, ht) = (36.0, 80.0 + 14.0 * vat as f64);
        let level = ht * (0.82 + 0.04 * (now * 0.7 + vat as f64).sin());
        for j in 0..((level / 3.0) as i64) {
            for i in 0..11 {
                let (bx, by) = (x - w / 2.0 + 3.0 + i as f64 * 3.0, ly - 90.0 + j as f64 * 3.0);
                let g = 0.7 + 0.3 * h(seed, i + (now * 2.0) as i64, j, 0x1C) as f32;
                p.blk(bx, by, 3.0, times(fluids[vat], g * 0.7));
            }
        }
        // Bubbles rising.
        for q in 0..5 {
            let u = ((now / 2.5 + h(seed, q, vat as i64, 0x1D)) % 1.0) as f64;
            p.blk(x - 8.0 + 16.0 * h(seed, q, vat as i64 + 9, 0x1D), ly - 90.0 + level * u, 2.0, times(fluids[vat], 1.4));
        }
        // The specimen: a drone suspended, twitching.
        let sp = p.v.to_screen(x, ly - 90.0 + level * 0.5 + 2.0 * (now * 1.3 + vat as f64).sin());
        let ang = (now * 0.4 + vat as f64).sin() as f32;
        crate::machines::draw_courier(&scr, sp, 700 + vat as u32, (ang.cos(), ang.sin()), lc, 0.5 + 0.5 * (now * 3.0 + vat as f64).sin().abs() as f32, &mut p.pos, &mut p.col);
    }
    let (rx, ry) = (lx + 95.0, ly - 40.0);
    for t in 0..6 {
        let a = now * 2.2 - t as f64 * 0.08;
        p.blk(rx + a.cos() * 70.0, ry + a.sin() * 22.0, 4.0, plasma[(1 + t).min(plasma.len() - 1)]);
    }
    for g in 0..2 {
        let (cx, cy) = (lx + 40.0 + g as f64 * 60.0, ly + 70.0 + 20.0 * g as f64);
        let t = (now * 7.0) as i64 + g * 13;
        let mut prev = (cx, cy);
        for i in 0..6 {
            let a = h(seed, t, i, 0x1E) * std::f64::consts::TAU;
            let rr = 15.0 * (i + 1) as f64 / 6.0;
            let pnt = (cx + a.cos() * rr, cy + a.sin() * rr);
            p.line(prev, pnt, 1.5, ion[1]);
            prev = pnt;
        }
        p.blk(cx, cy, 4.0, ion[0]);
    }
    // ---- The homecoming: the swarm back from its run streaming into the mass from the left.
    if let Some(b) = art.beat {
        let el = now - b;
        if (0.0..crate::home::BEAT_S).contains(&el) {
            p.light(1.0);
            let n = (120.0 + 50.0 * (art.beat_haul / 1e8).max(1.0).log10()).min(400.0) as u64;
            let head = 900.0 * (1.0 - (1.0 - (el / 2.4).min(1.0)).powi(2));
            for d in 0..n {
                let sp = head - d as f64 * 2.2;
                if sp < 0.0 {
                    break;
                }
                let x = -760.0 + sp;
                let (half, mid) = blob(seed, x.min(0.0), scale);
                if half > 0.0 && x > -360.0 * scale + 20.0 {
                    continue;
                }
                let y = mid + 6.0 * ((d as f64 * 0.4) + el * 2.0).sin();
                pt.paint(&mut p.pos, &mut p.col, members, 600_000 + d, if d % 6 == 0 { 2 } else { 0 }, 2, x / S, y / S, (1.0, 0.0));
            }
        }
    }
}

/// The beetles' look at home: their tanks a third full of the lower kinds, sloshing a little.
fn beetle_look(now: f64, lc: [f32; 3]) -> crate::eships::Look {
    let layers = [0.18, 0.14, 0.08, 0.0, 0.0];
    crate::eships::Look {
        layers,
        fill: layers.iter().sum(),
        best_kind: 2,
        top_kind: 0,
        level: 2,
        inflow: true,
        outflow: false,
        lc,
        lamp: 0.8 + 0.2 * (now * 1.1).sin() as f32,
        grav: (0.0, -1.0),
        roll: 0.0,
        bloom: None,
        show: crate::eships::Show::TODAY,
        sway: 0.0,
    }
}
