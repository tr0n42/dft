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
const SCENE_W: f64 = 1280.0;
const SCENE_H: f64 = 720.0;
/// Its depths: over everything in the world (effects are at 15, the fog at 8).
const Z_SKY: f32 = 39.0;
const Z_BACK: f32 = 39.5;
const Z_STILL: f32 = 40.0;
const Z_FRONT: f32 = 40.5;

/// The machines are drawn this many times their size in the runs (a cell two metres), so they
/// read at the home view's zoom.
const S: f64 = 2.0;

/// Where the complexes are (scene metres, y up) and what each covers.
// (All inside the swarm since 23 Dec, Benjamin: "these structures need to exist within the main
// swarm. Make the main swarm reactive to the mouse and run away with it".)
const HOARD: (f64, f64) = (-390.0, 85.0);
const GATEWAY: (f64, f64) = (0.0, 95.0);
const FORGE: (f64, f64) = (380.0, 70.0);
const ARCHIVE: (f64, f64) = (-360.0, -90.0);
const LABS: (f64, f64) = (370.0, -85.0);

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
    /// The pointer in the scene (smoothed: the swarm runs from where it has been), and how far each
    /// complex is uncovered (0..1, eased toward 1 while it is hovered).
    mouse: Option<(f64, f64)>,
    /// How strongly the swarm runs from the pointer (eased in when it comes over the window, out
    /// when it leaves), and where it has been (the wake, closing behind it).
    mouse_st: f32,
    trail: Vec<(f64, f64, f64)>,
    reveal: [f32; 5],
    last: f64,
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
    commands.insert_resource(HomeWorld { back, still, front, ents, sky, sky_img, sky_made: false, still_key: 0, barges: Vec::new(), barge_key: 0, mouse: None, mouse_st: 0.0, trail: Vec::new(), reveal: [0.0; 5], last: 0.0 });
}

/// Blocks onto a mesh, in world metres through the home view.
struct Pen {
    v: crate::view::View,
    pos: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
    /// The light on what is drawn now (hover: the complex lit, the rest dimmed).
    k: f32,
    /// The scene's grid (px): a machine cell, S metres. Every block is a whole number of cells and
    /// sits on the grid (the art critic, 23 Dec: "seven grains in one frame").
    g: f32,
}

impl Pen {
    fn new(v: crate::view::View) -> Pen {
        let g = (S / v.mpp) as f32;
        Pen { v, pos: Vec::new(), col: Vec::new(), k: 1.0, g }
    }
    /// A block of at least `size` metres (a whole number of cells, at least one), its middle at
    /// world (x, y), on the grid, sRGB colour: cells tile with no gaps.
    fn blk(&mut self, x: f64, y: f64, size: f64, c: [f32; 3]) {
        let p = self.v.to_screen(x, y);
        let g = self.g;
        let n = ((size / S) as f32 - 0.25).ceil().max(1.0);
        let (ix, iy) = ((p.x / g - n * 0.5 + 0.5).floor(), (p.y / g - n * 0.5 + 0.5).floor());
        self.quad((ix * g).round(), (iy * g).round(), ((ix + n) * g).round(), ((iy + n) * g).round(), c);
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
    /// A sagging cable from a to b, down by `sag` metres at its middle.
    fn cable_sag(&mut self, a: (f64, f64), b: (f64, f64), sag: f64, w: f64, c: [f32; 3]) {
        self.cable(a, b, sag, w, c);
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

/// The swarm's half width and its greatest half height (m): it holds every complex.
const BLOB_HW: f64 = 612.0;
/// How long the wake behind the pointer takes to close (s).
const WAKE_S: f64 = 1.6;

/// Where a member of the swarm (a drone or a block of its body) is pushed to by the places the swarm
/// keeps clear of: each opens a hollow of its strength's size by moving everything outward so that
/// the area is kept (r' = sqrt(r^2 + R^2)): the density outside stays what it was, with no rim
/// where the pushed ones pile up (art critic, 23 Dec). Its edge is ragged by direction and member,
/// and it eases back to no push by four radii. Returns the new place and its heading, if moved.
fn flee(seed: u64, k: u64, x: f64, y: f64, zones: &[(f64, f64, f64, f64, f64)], now: f64) -> (f64, f64, Option<(f64, f64)>) {
    let (mut x, mut y) = (x, y);
    let mut dir = None;
    let own = 0.85 + 0.3 * h(seed, k as i64, 16, 0x5A2);
    for (zi, &(cx, cy, rx, ry, st)) in zones.iter().enumerate() {
        if st <= 0.0 {
            continue;
        }
        let (dx, dy) = ((x - cx) / rx, (y - cy) / ry);
        let q2 = dx * dx + dy * dy;
        if q2 > 16.0 {
            continue;
        }
        let q = q2.sqrt();
        let (ux, uy) = if q > 1e-4 { (dx / q, dy / q) } else { let a = h(seed, k as i64, 15, 0x5A2) * std::f64::consts::TAU; (a.cos(), a.sin()) };
        let a = uy.atan2(ux);
        let p = h(seed, zi as i64, 1, 0x5F1) * 6.0;
        let rag = 0.82 + 0.12 * (3.0 * a + p).sin() + 0.08 * (5.0 * a + p * 1.7 + now * 0.6).sin();
        let r0 = rag * own * st;
        let qn = (q2 + r0 * r0).sqrt();
        let blend = (4.0 - q).clamp(0.0, 1.0);
        let to = q + (qn - q) * blend;
        // (A little swirl near the middle, so they run round as well as out.)
        let sw = 0.35 * st * (-q * 1.5).exp();
        let (vx, vy) = (ux - uy * sw, uy + ux * sw);
        x = cx + vx * to * rx;
        y = cy + vy * to * ry;
        if q < 1.6 {
            dir = Some((vx, vy));
        }
    }
    (x, y, dir)
}
const BLOB_HH: f64 = 323.0;

/// The swarm's outline: half its height at x (a long lumpy mass), its middle line.
fn blob(seed: u64, x: f64, scale: f64) -> (f64, f64) {
    let _ = scale;
    let hw = BLOB_HW;
    let u = x / hw;
    if u.abs() >= 1.0 {
        return (0.0, 0.0);
    }
    // (Its thickness swells and thins 3:1 along it: the director's answer for the band, Q2.)
    let base = (1.0 - u.abs().powf(3.2)).max(0.0).powf(0.5);
    // (Lumpy, not a capsule (art critic, 23 Dec): it swells round each complex's column, so they lie
    // deep inside it, and pinches between them, about 2:1, with smaller lumps on top.)
    // (Waists at about half the greatest thickness between the swells, no two swells alike: S4.)
    let swell: f64 = [(HOARD.0, 1.0), (GATEWAY.0, 0.85), (FORGE.0, 1.1)].iter().map(|(c, k)| k * (-((x - c) / 140.0).powi(2)).exp()).fold(0.0, f64::max);
    let lump = 0.5 + 0.48 * swell + 0.07 * (x / 97.0 + h(seed, 1, 0, 3) * 6.0).sin() + 0.04 * (x / 37.0 + h(seed, 2, 0, 3) * 6.0).sin() + 0.02 * (x / 13.0).sin();
    let mid = -10.0 + 26.0 * (x / 210.0 + h(seed, 3, 0, 3) * 6.0).sin();
    (BLOB_HH * base * lump.max(0.3), mid)
}

/// The scene's view for a window (w, h) in points.
fn view_for(w: f64, h: f64) -> crate::view::View {
    // (One grain, the director's S1: the scene is 640 x 360 cells of 2 m, each a whole number of
    // pixels, 3 at 1080p; any extra window is sky.)
    let g = (w / (SCENE_W / S)).min(h / (SCENE_H / S)).floor().max(1.0);
    crate::view::View { x: 0.0, y: 0.0, mpp: S / g, w, h }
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
        (Work::Hoard, [HOARD.0 - 175.0, HOARD.1 - 90.0, HOARD.0 + 175.0, HOARD.1 + 90.0]),
        (Work::Survey, [GATEWAY.0 - 130.0, GATEWAY.1 - 80.0, GATEWAY.0 + 130.0, GATEWAY.1 + 140.0]),
        (Work::Forge, [FORGE.0 - 175.0, FORGE.1 - 125.0, FORGE.0 + 175.0, FORGE.1 + 120.0]),
        (Work::Archive, [ARCHIVE.0 - 175.0, ARCHIVE.1 - 110.0, ARCHIVE.0 + 175.0, ARCHIVE.1 + 125.0]),
        (Work::Wheel, [LABS.0 - 175.0, LABS.1 - 115.0, LABS.0 + 175.0, LABS.1 + 125.0]),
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
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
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
                    px[o + q] = (sky[k + q] as f32 * 0.2) as u8;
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
    layout.archive = Some(to_points(&v, ARCHIVE.0 - 175.0, ARCHIVE.1 + 52.0, ARCHIVE.0 + 175.0, ARCHIVE.1 + 92.0));
    let hover = art.hover;
    // The pointer in the scene, smoothed (the swarm runs from it), and each complex uncovered while
    // it is hovered.
    let dt = (now - hw.last).clamp(0.0, 0.1);
    hw.last = now;
    let mut cursor = if c.page == crate::campaign::Page::City { windows.single().ok().and_then(|w| w.cursor_position()) } else { None };
    // (DFT_HOME_MOUSE=x,y, the pointer as shares of the window, for filming.)
    let fake = std::env::var("DFT_HOME_MOUSE").ok().and_then(|v| v.split_once(',').and_then(|(a, b)| Some((a.parse::<f32>().ok()?, b.parse::<f32>().ok()?))));
    if let Some((fx, fy)) = fake {
        cursor = Some(Vec2::new(fx * v.w as f32, fy * v.h as f32));
    }
    let target = cursor.map(|cp| ((cp.x as f64 - v.w * 0.5) * v.mpp, (v.h * 0.5 - cp.y as f64) * v.mpp));
    // (Eased in and out: nothing pops when the pointer comes over the window or leaves it.)
    hw.mouse = match (hw.mouse, target) {
        (Some(m), Some(t)) => {
            let k = 1.0 - (-dt / 0.12).exp();
            Some((m.0 + (t.0 - m.0) * k, m.1 + (t.1 - m.1) * k))
        }
        (None, t) => t,
        (m, None) => m,
    };
    let want_st = if target.is_some() { 1.0 } else { 0.0 };
    // (In over 0.25 s, out over 0.7 s: the director's S2.)
    let tau = if want_st > hw.mouse_st { 0.25 } else { 0.7 };
    hw.mouse_st += (want_st - hw.mouse_st) * (1.0 - (-dt / tau).exp()) as f32;
    if let Some(m) = hw.mouse {
        let moved = hw.trail.last().is_none_or(|t| (t.0 - m.0).hypot(t.1 - m.1) > 35.0);
        if moved && target.is_some() {
            hw.trail.push((m.0, m.1, now));
        }
    }
    hw.trail.retain(|t| now - t.2 < WAKE_S);
    let order = [Work::Hoard, Work::Survey, Work::Forge, Work::Archive, Work::Wheel];
    for (i, w) in order.iter().enumerate() {
        let faked = fake.is_some() && cursor.is_some_and(|cp| layout.works.iter().any(|(ww, r)| ww == w && r.contains(egui::pos2(cp.x, cp.y))));
        let want = if hover == Some(*w) || faked { 1.0 } else { 0.0 };
        let r = &mut hw.reveal[i];
        *r += (want - *r) * (1.0 - (-dt / 0.3).exp()) as f32;
    }
    // The places the swarm keeps clear of: round the pointer, and a hovered complex whole.
    let mut zones: Vec<(f64, f64, f64, f64, f64)> = Vec::new();
    if let Some((mx, my)) = hw.mouse
        && hw.mouse_st > 0.01
    {
        let st = hw.mouse_st as f64;
        zones.push((mx, my, 120.0, 120.0, st * st * (3.0 - 2.0 * st)));
        // The wake: where the pointer has been, closing over 1.6 s (the newest is under it).
        for t in hw.trail.iter().rev().skip(1) {
            let age = ((now - t.2) / WAKE_S).clamp(0.0, 1.0);
            let k = (1.0 - age) * (1.0 - age) * 0.75 * st;
            if k > 0.02 {
                zones.push((t.0, t.1, 120.0 * (1.0 - 0.35 * age), 120.0 * (1.0 - 0.35 * age), k));
            }
        }
    }
    for (i, (_, b)) in boxes().iter().enumerate() {
        let r = hw.reveal[i] as f64;
        if r > 0.01 {
            zones.push(((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0, (b[2] - b[0]) / 2.0 * 1.15, (b[3] - b[1]) / 2.0 * 1.15, r * r * (3.0 - 2.0 * r)));
        }
    }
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
    let flying = art.beat.is_some_and(|b| now - b < crate::home::BEAT_S);
    let skey = hash(seed, (v.w as i64) << 16 | v.h as i64, hover.map_or(0, |w| w as i64 + 1), hash(bkey, stage as i64, (scale * 1000.0) as i64, 0x5717 ^ flying as u64));
    if hw.still_key != skey {
        let mut p = Pen::new(v);
        still(&mut p, seed, scale, stage, &hw.barges, n_barges, &lit, dim_swarm, flying);
        set_mesh(&mut meshes, &hw.still, p.pos, p.col);
        hw.still_key = skey;
    }
    // ---- Behind: the star, the swarm's far drones.
    let mut back = Pen::new(v);
    back.light(lit(Work::Forge));
    // (The drones drawn at the machines' scale: a view at half the metres a pixel, every place in
    // it halved.)
    let pv = crate::view::View { mpp: v.mpp / S, ..v };
    let painter = {
        let mut pt = crate::swarmview::Painter::new(&pv, now, lc, seed);
        pt.light = None;
        pt
    };
    let mut members = 0usize;
    let n_drones = (11000.0 + 2500.0 * (mass / 1e8).max(1.0).log10()).min(17000.0) as u64;
    body(&mut back, seed, scale, dim_swarm, &zones, now);
    back.light(lit(Work::Forge));
    star(&mut back, seed, stage, now);
    swarm(&painter, &mut back, &mut members, seed, scale, now, n_drones, 0, dim_swarm, &zones);
    set_mesh(&mut meshes, &hw.back, back.pos, back.col);
    // ---- In front: the near drones, the moving machines, the sparks and arcs.
    let mut front = Pen::new(v);
    veil(&mut front, seed, dim_swarm, &zones, now);
    swarm(&painter, &mut front, &mut members, seed, scale, now, n_drones, 1, dim_swarm, &zones);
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
/// The swarm's body behind its drones: a dark mass, ragged at its edge, so it reads as one thing;
/// it parts with the drones (6 m blocks, over the game's threads).
fn body(pen: &mut Pen, seed: u64, scale: f64, dim: f32, zones: &[(f64, f64, f64, f64, f64)], now: f64) {
    use rayon::prelude::*;
    const B: f64 = 6.0;
    let cols = (2.0 * BLOB_HW / B) as i64;
    let cells: Vec<Vec<(f64, f64, f64, f32)>> = (0..cols)
        .into_par_iter()
        .map(|ci| {
            let x = -BLOB_HW + ci as f64 * B;
            let (half, mid) = blob(seed, x, scale);
            let ends = (1.0 - (x / BLOB_HW).abs()).min(0.3) / 0.3;
            let mut out = Vec::new();
            let mut y = -half * 0.7;
            while y < half * 0.7 {
                let edge = (1.0 - (y / (half * 0.7)).abs()) * ends;
                let (ix, iy) = ((x / B) as i64, (y / B).floor() as i64);
                if h(seed, ix, iy, 0x5AB) < edge * 1.6 {
                    let g = h(seed, ix, iy, 0x5AC);
                    let (fx, fy, _) = flee(seed, (ix * 4096 + iy) as u64, x, mid + y, zones, now);
                    out.push((fx, fy, g, 0.8 + 0.3 * edge as f32));
                }
                y += B;
            }
            out
        })
        .collect();
    pen.light(dim);
    for col in cells {
        for (x, y, g, k) in col {
            // (A cell over its size: moved off the grid, neighbours would leave seams.)
            pen.blk(x, y, B + S, times(m(Metal::Dark, g as f32), k));
        }
    }
}

/// The veil (the director's S4, the cinematic critic's challenge): the swarm's dark body lying over
/// each complex at rest, in clumps that churn slowly, about 55% cover, so its working light leaks
/// through and moving the pointer toward it parts the veil like a curtain (the same hollow as the
/// drones, and the hovered complex's own opening).
fn veil(pen: &mut Pen, seed: u64, dim: f32, zones: &[(f64, f64, f64, f64, f64)], now: f64) {
    const B: f64 = 6.0;
    let cover = crate::tune::screen("home_veil", 0.55);
    pen.light(dim);
    for (wi, (_, b)) in boxes().iter().enumerate() {
        let (cx, cy) = ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
        let (rx, ry) = ((b[2] - b[0]) / 2.0 * 1.05, (b[3] - b[1]) / 2.0 * 1.05);
        let (nx, ny) = ((rx / B) as i64, (ry / B) as i64);
        for j in -ny..=ny {
            for i in -nx..=nx {
                let (u, v) = (i as f64 * B / rx, j as f64 * B / ry);
                let q = (u * u + v * v).sqrt();
                if q > 1.0 {
                    continue;
                }
                // Clumps: a slow noise over the cells, drifting.
                let t = now * 0.08;
                let (gx, gy) = ((i as f64 * 0.22 + t + wi as f64 * 7.0), (j as f64 * 0.22 - t * 0.7));
                let n = 0.5 + 0.25 * (gx.sin() * gy.cos()) + 0.25 * ((gx * 1.7 + 1.3).cos() * (gy * 2.1 + 0.4).sin());
                let keep = cover * (1.0 - q.powi(4)) * (0.6 + 0.8 * n);
                let id = (wi as i64 * 1_000_000 + j * 1000 + i) as u64;
                if h(seed, id as i64, 0, 0x5E1) > keep {
                    continue;
                }
                let (x, y) = (cx + i as f64 * B + 2.0 * (now * 0.4 + id as f64).sin(), cy + j as f64 * B + 1.5 * (now * 0.3 + id as f64 * 1.7).cos());
                let (x, y, _) = flee(seed, id, x, y, zones, now);
                let g = h(seed, id as i64, 1, 0x5E1);
                pen.blk(x, y, B, times(m(Metal::Dark, g as f32), 0.95));
            }
        }
    }
}

fn swarm(pt: &crate::swarmview::Painter, pen: &mut Pen, members: &mut usize, seed: u64, scale: f64, now: f64, n: u64, part: u8, dim: f32, zones: &[(f64, f64, f64, f64, f64)]) {
    use rayon::prelude::*;
    let hw = BLOB_HW * 0.98;
    let _ = scale;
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
                    // Circulating in long loops of their own length and middle, along the mass and
                    // back (never pinched to its tips, never jumping from one end to the other).
                    // (In ropes: each of 40 shares its loop, its drones strung along it.)
                    let rope_id = (k % 40) as i64;
                    let g = |s: u64| h(seed, rope_id, s as i64, 0x5A3);
                    let len = hw * (0.25 + 0.6 * g(3));
                    let cx = (g(4) * 2.0 - 1.0) * (hw * 0.9 - len).max(0.0);
                    let depth = 0.15 + 0.6 * g(5) + 0.04 * (r(5) - 0.5);
                    let w = (14.0 + 18.0 * g(12)) / len * if g(13) < 0.5 { 1.0 } else { -1.0 };
                    let th = now * w + g(14) * std::f64::consts::TAU + (k / 40) as f64 * 0.012 + 0.02 * r(14);
                    let x = cx + len * th.cos();
                    let (half, mid) = blob(seed, x, scale);
                    let y = mid + depth * half * th.sin() + 2.0 * (now * 0.9 + k as f64 * 0.3).sin();
                    (x, y, (-th.sin() * w.signum(), th.cos() * w.signum() * 0.4))
                } else {
                    // Milling round a home place inside the mass.
                    let x0 = (r(6) * 2.0 - 1.0) * hw * 0.97;
                    let (half, mid) = blob(seed, x0, scale);
                    // (Denser toward its middle line, thinning to nothing at its edges in clumps.)
                    let v = r(7) * 2.0 - 1.0;
                    // (Densest along its middle, never at its edges: 15 Dec.)
                    let vv = v.signum() * v.abs().powf(1.7);
                    let clump = h(seed, (x0 / 6.0) as i64, (vv * 8.0) as i64, 0x5A9);
                    if vv.abs() > 0.65 && clump < 0.5 {
                        continue;
                    }
                    let y0 = mid + vv * half;
                    let rad = 4.0 + 14.0 * r(8);
                    let w = (0.5 + 1.0 * r(9)) * if r(10) < 0.5 { 1.0 } else { -1.0 };
                    let a = now * w + r(11) * std::f64::consts::TAU;
                    (x0 + rad * a.cos(), y0 + rad * 0.6 * a.sin(), (-a.sin() * w.signum(), a.cos() * w.signum()))
                };
                // Running from the pointer and off a hovered complex.
                let (x, y, fled) = flee(seed, k, x, y, zones, now);
                let dir = fled.unwrap_or(dir);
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

/// The Hoard's barges at this share of their home size (so the yard fits its place in the swarm).
const HOARD_K: f64 = 1.0;

/// Where the Hoard's barge `i` lies: hull to hull in rows of three, more rows as it fills.
fn bay(i: usize, barges: &[Barge]) -> (f64, f64) {
    let (hx, hy) = HOARD;
    let col = i % 3;
    let row = i / 3;
    // (The row's barges side by side, each its own length, touching.)
    let w = |k: usize| barges.get(k).map_or(60.0, |b| b.w as f64 * S * HOARD_K);
    let start = row * 3;
    let row_w: f64 = (start..start + 3).map(w).sum::<f64>() + 8.0;
    let mut x = hx - row_w / 2.0;
    for k in start..start + col {
        x += w(k) + 4.0;
    }
    (x + w(start + col) / 2.0, hy + 60.0 - row as f64 * 42.0)
}

/// A spire of the Archive: barges stood on end, stacked (their holds the records); its foot and top.
fn spire(seed: u64, s: i64, barges: &[Barge]) -> (f64, f64, f64, Vec<usize>) {
    let (ax, ay) = ARCHIVE;
    let x = ax - 140.0 + s as f64 * 56.0;
    let base = ay - 110.0;
    let want = 80.0 + 70.0 * h(seed, s, 0, 0xA2);
    let mut top = base;
    let mut parts = Vec::new();
    let mut k = 2 + s as usize;
    while top < base + want && parts.len() < 4 {
        let idx = k % barges.len().max(1);
        // (At the size each part is drawn: the tip on the spire, where the arcs strike.)
        top += barges.get(idx).map_or(60.0, |b| b.w as f64 * S) * 0.6 * (1.0 - 0.12 * parts.len() as f64);
        parts.push(idx);
        k += 5;
    }
    (x, base, top, parts)
}

/// A barge stood on end at `k` times its home size, its foot at (x, y).
fn barge_upright(pen: &mut Pen, b: &Barge, x: f64, y: f64, k: f64) {
    let cell = S * k;
    for j in 0..b.h {
        for i in 0..b.w {
            let q = (j * b.w + i) * 4;
            let (wx, wy) = (x + (j as f64 - b.h as f64 / 2.0) * cell, y + i as f64 * cell);
            if b.lamps[q + 3] > 0 {
                pen.blk(wx, wy, cell, crate::energy_art::ION.0[2]);
            } else if b.px[q + 3] > 0 {
                pen.blk(wx, wy, cell, [b.px[q] as f32 / 255.0, b.px[q + 1] as f32 / 255.0, b.px[q + 2] as f32 / 255.0]);
            }
        }
    }
}

/// The still structures: built from the swarm's own hulls (the art critic, 23 Dec: "Add no new
/// primitives at all"), joined by sinew.
#[allow(clippy::too_many_arguments)]
fn still(p: &mut Pen, seed: u64, _scale: f64, stage: usize, barges: &[Barge], n_barges: usize, lit: &dyn Fn(Work) -> f32, _dim_swarm: f32, flying: bool) {
    let sinew = crate::parts::PRIMER[3];
    // ---- The Hoard: barges hull to hull, rows of three, lashed together with sinew.
    p.light(lit(Work::Hoard));
    let parked = n_barges.min(barges.len());
    for i in 0..parked {
        // (The newest is still flying home with the haul: the homecoming.)
        if flying && i + 1 == parked {
            continue;
        }
        let (x, y) = bay(i, barges);
        barge_scaled(p, &barges[i], x, y, HOARD_K, i % 2 == 1, 0.0, [0.0; 3]);
        // Lashings to the one beside it and the one above.
        let bw = barges[i].w as f64 * S * HOARD_K;
        let bh = barges[i].h as f64 * S * HOARD_K;
        if i % 3 != 2 && i + 1 < parked {
            let (x2, y2) = bay(i + 1, barges);
            for dy in [-bh * 0.25, bh * 0.25] {
                p.cable_sag((x + bw / 2.0 - 2.0, y + dy), (x2 - barges[i + 1].w as f64 * S * HOARD_K / 2.0 + 2.0, y2 + dy), 3.0, 2.0, sinew);
            }
        }
        if i >= 3 {
            let (x2, y2) = bay(i - 3, barges);
            p.cable_sag((x, y + bh / 2.0), (x2, y2 - barges[i - 3].h as f64 * S * HOARD_K / 2.0), 2.0, 2.0, sinew);
        }
    }
    // ---- The Gateway: the observatory's receiver and scope, built of plates (the kit itself and
    // the swarm engulfing it are drawn in moving()).
    p.light(lit(Work::Survey));
    let (gx, gy) = GATEWAY;
    let (cx, cy, r) = (gx - 40.0, gy + 95.0, 26.0);
    // The receiver: a solid bowl, its face lit.
    for j in 0..=(r as i64 / 2) {
        for i in -(r as i64 / 2)..=(r as i64 / 2) {
            let (dx, dy) = (i as f64 * 2.0, j as f64 * 2.0);
            let d = (dx * dx + (dy - r * 0.9).powi(2)).sqrt();
            if dy > r * 0.55 || d < r * 0.7 || d > r {
                continue;
            }
            let face = d < r * 0.78;
            p.blk(cx + dx, cy + dy - r * 0.4, 2.0, if face { m(Metal::Light, 0.5) } else { m(Metal::Armour, h(seed, i, j, 0x6D) as f32) });
        }
    }
    p.line((cx, cy - r * 0.45), (cx, cy - 40.0), 4.0, m(Metal::Strut, 0.5));
    // The scope: a long ribbed tube leaning up and out.
    let (s0, s1) = ((gx + 25.0, gy + 70.0), (gx + 90.0, gy + 135.0));
    p.line(s0, s1, 8.0, m(Metal::Armour, 0.6));
    for k in 0..6 {
        let u = k as f64 / 5.0;
        p.blk(s0.0 + (s1.0 - s0.0) * u, s0.1 + (s1.1 - s0.1) * u, 10.0, m(Metal::Bone, 0.5));
    }
    p.line((gx + 25.0, gy + 70.0), (gx + 25.0, gy + 40.0), 4.0, m(Metal::Strut, 0.5));
    for k in 0..3 {
        let x = gx - 85.0 + k as f64 * 12.0;
        p.line((x, gy + 50.0), (x, gy + 85.0 + 10.0 * k as f64), 2.0, m(Metal::Strut, 0.7));
    }
    // ---- The Stellar Forge: the cage tight round the star, plates uneven, some missing; the
    // foundry's frame (its hull assembles in moving()).
    p.light(lit(Work::Forge));
    let (fx, fy) = FORGE;
    let sr = star_radius(stage);
    let cr = sr + 14.0;
    for seg in 0..11 {
        if h(seed, seg, 0, 0xEF) < 0.2 {
            continue;
        }
        let a0 = seg as f64 / 11.0 * std::f64::consts::TAU + 0.3 * h(seed, seg, 1, 0xEF);
        let a1 = a0 + std::f64::consts::TAU / 11.0 * (0.5 + 0.35 * h(seed, seg, 2, 0xEF));
        let rr = cr + 6.0 * (h(seed, seg, 3, 0xEF) - 0.5);
        let n = 16;
        for i in 0..=n {
            let a = a0 + (a1 - a0) * i as f64 / n as f64;
            let (x, y) = (fx + a.cos() * rr, fy + a.sin() * rr);
            p.blk(x, y, 6.0, m(Metal::Armour, h(seed, seg, i, 0xF0) as f32));
            p.blk(x + a.cos() * 5.0, y + a.sin() * 5.0, 4.0, m(Metal::Strut, 0.3));
            if i % 5 == 0 {
                p.blk(x + a.cos() * 9.0, y + a.sin() * 9.0, 4.0, m(Metal::Bone, 0.5));
            }
        }
    }
    // ---- The Archive: spires of barges stood on end, their holds the records.
    p.light(lit(Work::Archive));
    for s_ in 0..6 {
        let (x, base, _, parts) = spire(seed, s_, barges);
        let mut y = base;
        for (k, idx) in parts.iter().enumerate() {
            let b = &barges[*idx];
            let kk = 0.6 * (1.0 - 0.12 * k as f64);
            barge_upright(p, b, x, y, kk);
            y += b.w as f64 * S * kk;
        }
    }
    // ---- The Evolutionary Accelerator: on a hull for a deck, vat frames, the ring, globes.
    p.light(lit(Work::Wheel));
    let (lx, ly) = LABS;
    if let Some(b) = barges.get(barges.len().saturating_sub(4)) {
        barge_scaled(p, b, lx - 40.0, ly - 110.0, 1.4, false, 0.0, [0.0; 3]);
    }
    for vat in 0..3 {
        let x = lx - 140.0 + vat as f64 * 50.0;
        let (w, ht) = (36.0, 80.0 + 14.0 * vat as f64);
        for side in [-1.0, 1.0] {
            p.line((x + side * w / 2.0, ly - 92.0), (x + side * w / 2.0, ly - 92.0 + ht), 4.0, m(Metal::Strut, 0.5));
        }
        for k in 0..3 {
            let y = ly - 92.0 + k as f64 * ht / 2.0;
            p.line((x - w / 2.0 - 2.0, y), (x + w / 2.0 + 2.0, y), 4.0, step(&crate::parts::BRASS, 1 + k % 2));
        }
    }
    // The ring: an accelerator seen edge on, a thick band of plates.
    let (rx, ry) = (lx + 95.0, ly - 40.0);
    for i in 0..120 {
        let a = i as f64 / 120.0 * std::f64::consts::TAU;
        for band in 0..2 {
            let rr = 70.0 + band as f64 * 6.0;
            p.blk(rx + a.cos() * rr, ry + a.sin() * (20.0 + band as f64 * 3.0), 4.0, m(if i % 12 == 0 { Metal::Bone } else if band == 0 { Metal::Armour } else { Metal::Strut }, h(seed, i, band, 0x1B) as f32));
        }
    }
    p.line((rx, ly - 92.0), (rx, ry - 22.0), 6.0, m(Metal::Strut, 0.5));
    // Globes: solid glass on stems, dark inside, a lit rim at the top.
    for g in 0..2 {
        let (cx, cy) = (lx + 40.0 + g as f64 * 60.0, ly + 70.0 + 20.0 * g as f64);
        p.line((cx, ly - 92.0), (cx, cy - 18.0), 4.0, m(Metal::Strut, 0.6));
        let n = 9;
        for j in -n..=n {
            for i in -n..=n {
                let (dx, dy) = (i as f64 * 2.0, j as f64 * 2.0);
                let d = (dx * dx + dy * dy).sqrt();
                if d > 18.0 {
                    continue;
                }
                let rim = d > 15.0 && dy > 4.0;
                p.blk(cx + dx, cy + dy, 2.0, if rim { step(&crate::parts::VERDI, 0) } else { times(step(&crate::parts::VERDI, 2), 0.35) });
            }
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
    // The fusion star's rules (the director's answers, round 2, art 4; acc_devices.rs `fusion`):
    // granules of 3-5 cells with darker lanes between them, re-forming over 6-10 s; the outer two
    // cells a step down; one or two spot groups; a bulge toward its slack side. No bullseye, no
    // flicker: every colour is a granule's or a lane's, by stage.
    let pal: &[[f32; 3]] = match stage {
        3 => crate::energy_art::PLASMA.0,
        4 => crate::energy_art::ION.0,
        _ => fire,
    };
    let (gran, lane) = match stage.min(4) {
        0 => (2usize, 3usize),
        1 => (1, 2),
        2 => (0, 2),
        _ => (0, 2),
    };
    let shift = 0;
    let bs = S;
    let cell = 8.0;
    // A granule's middle: one per 8 m square, wandering slowly round its home (6-10 s a turn).
    let centre = |gi: i64, gj: i64| -> (f64, f64) {
        let per = 6.0 + 4.0 * h(seed, gi, gj, 0x571);
        let a = now / per * std::f64::consts::TAU + h(seed, gi, gj, 0x572) * 6.3;
        ((gi as f64 + 0.5 + 0.3 * a.cos()) * cell, (gj as f64 + 0.5 + 0.3 * a.sin()) * cell)
    };
    let slack = h(seed, 1, 1, 0x573) * std::f64::consts::TAU + 0.1 * (now * 0.2).sin();
    let spot = (slack + 2.2, 0.45);
    let n = (r * 1.1 / bs) as i64;
    for j in -n..=n {
        for i in -n..=n {
            let (x, y) = (i as f64 * bs, j as f64 * bs);
            let a = y.atan2(x);
            let rim = r * (1.0 + 0.07 * (a - slack).cos() + 0.02 * (3.0 * a + now * 0.3).sin());
            let d = (x * x + y * y).sqrt();
            if d > rim {
                continue;
            }
            let (gi, gj) = ((x / cell).floor() as i64, (y / cell).floor() as i64);
            let (mut f1, mut f2) = (f64::MAX, f64::MAX);
            for dj in -1..=1 {
                for di in -1..=1 {
                    let c = centre(gi + di, gj + dj);
                    let dd = ((x - c.0).powi(2) + (y - c.1).powi(2)).sqrt();
                    if dd < f1 {
                        f2 = f1;
                        f1 = dd;
                    } else if dd < f2 {
                        f2 = dd;
                    }
                }
            }
            let mut k = if f2 - f1 < 2.2 { lane } else { gran + if h(seed, gi, gj, 0x574) < 0.3 && stage == 2 { 1 } else { 0 } };
            if d > rim - 2.0 * bs {
                k += 1;
            }
            let (sx, sy) = (spot.0.cos() * r * spot.1, spot.0.sin() * r * spot.1);
            if ((x - sx).powi(2) + (y - sy).powi(2)).sqrt() < r * 0.16 && f2 - f1 > 1.0 {
                k += 2;
            }
            p.blk(fx + x, fy + y, bs, pal[(k + shift).min(pal.len() - 1)]);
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
    let scr_ship = crate::machines::Screen { mpp: p.v.mpp, w: p.v.w as f32, h: p.v.h as f32 };
    // ---- The Hoard: barges shuttling between the yard and the swarm, couriers between.
    p.light(lit(Work::Hoard));
    let (hx, hy) = HOARD;
    for k in 0..3usize {
        let b = &barges[(n_barges + k).min(barges.len() - 1)];
        let period = 22.0 + 7.0 * k as f64;
        let u = ((now / period + k as f64 * 0.37) % 1.0) * 2.0;
        let (tri, out) = if u < 1.0 { (u, true) } else { (2.0 - u, false) };
        let e = tri * tri * (3.0 - 2.0 * tri);
        let a = (hx + 120.0 + 30.0 * k as f64, hy - 110.0 - 15.0 * k as f64);
        let bpt = (-120.0 + 60.0 * k as f64, -20.0 - 40.0 * k as f64);
        let (x, y) = (a.0 + (bpt.0 - a.0) * e, a.1 + (bpt.1 - a.1) * e - 18.0 * (e * (1.0 - e) * 4.0));
        barge_scaled(p, b, x, y, HOARD_K, !out, crate::lights::Lights::glimmer(now, k as u64), lc);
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
    // The starter kit: the furnace ship that will power the next meal, the first cargo hull beside
    // it (what lands in the run's opening: units/arrival.rs).
    let bob = 1.5 * (now * 0.6).sin();
    furnace(p, seed, gx - 40.0, gy - 5.0 + bob, 4.0);
    if let Some(b) = barges.get(barges.len() - 3) {
        barge_scaled(p, b, gx + 62.0, gy - 20.0 + bob, 0.8, false, crate::lights::Lights::glimmer(now, 98), lc);
    }
    // A seed swarm milling round it.
    // (Engulfing the kit as the swarm engulfs a build: a ragged sleeve, thick where it is thick.)
    for k in 0..360u64 {
        let a = now * (0.4 + 0.3 * h(seed, k as i64, 0, 0x6B)) + h(seed, k as i64, 1, 0x6B) * std::f64::consts::TAU;
        // (Each its own breathing radius: no shared lobes, 14 Dec.)
        let rr = (28.0 + 34.0 * h(seed, k as i64, 2, 0x6B)) * (0.85 + 0.2 * (now * (0.5 + h(seed, k as i64, 3, 0x6B)) + k as f64 * 1.3).sin());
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
        let d = cr + 42.0;
        let (sx, sy) = (fx + a.cos() * d, fy + a.sin() * d);
        // The plasma running out to its intake, in pulses.
        let n = ((d - sr - 20.0) / 2.0).max(4.0) as usize;
        for i in 0..n {
            let u = i as f64 / n as f64;
            let pulse = ((u * 3.0 - now * 1.4 + id as f64).rem_euclid(1.0) < 0.35) as usize;
            let rr = sr + (d - sr - 20.0) * u;
            p.blk(fx + a.cos() * rr, fy + a.sin() * rr, 4.0, plasma[(3 - pulse * 2).min(plasma.len() - 1)]);
            if pulse == 1 {
                p.blk(fx + a.cos() * rr, fy + a.sin() * rr, 2.0, plasma[0]);
            }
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
    // Containment drones circling the star inside its cage (lanterns), barely holding it.
    for k in 0..24u64 {
        let a = now * (0.25 + 0.15 * h(seed, k as i64, 0, 0xF6)) * if k % 2 == 0 { 1.0 } else { -1.0 } + h(seed, k as i64, 1, 0xF6) * std::f64::consts::TAU;
        let rr = sr * (1.12 + 0.18 * h(seed, k as i64, 2, 0xF6));
        pt.paint(&mut p.pos, &mut p.col, members, 850_000 + k, 3, 2, (fx + a.cos() * rr) / S, (fy + a.sin() * rr) / S, (-a.sin(), a.cos()));
    }
    // A flare, now and then (8-25 s apart): a whip of fire out to the cage, the plate it lashes glowing
    // and cooling after (the barely-tamed star: 18 Dec).
    let (slot, t_in) = event(seed, now, 8.0, 25.0, 0xF1A);
    if t_in < 4.0 {
        let a = h(seed, slot, 0, 0xF1B) * std::f64::consts::TAU;
        let reach = (t_in / 0.6).min(1.0) * (cr - sr + 6.0);
        let fade = if t_in < 1.4 { 1.0 } else { 0.0 };
        if fade > 0.0 {
            for i in 0..30 {
                let u = i as f64 / 29.0;
                let wob = (u * 7.0 + now * 9.0).sin() * 5.0 * u;
                let rr = sr + reach * u;
                p.blk(fx + a.cos() * rr - a.sin() * wob, fy + a.sin() * rr + a.cos() * wob, 5.0 - 3.0 * u, fire[(1 + (u * 3.0) as usize).min(fire.len() - 1)]);
            }
        }
        // The plate it hit, glowing and cooling.
        let heat = (1.0 - (t_in - 0.6).max(0.0) / 3.4).clamp(0.0, 1.0);
        if t_in > 0.5 {
            for i in 0..8 {
                let aa = a + (i as f64 - 3.5) * 0.03;
                p.blk(fx + aa.cos() * cr, fy + aa.sin() * cr, 8.0, fire[(1.0 + 4.0 * (1.0 - heat)) as usize]);
            }
        }
    }
    // The foundry's new hull assembling, row by row, sparks at the line it is built to.
    let (ox, oy) = (fx - 130.0, fy - 95.0);
    if let Some(b) = barges.get(barges.len().saturating_sub(2)) {
        let prog = (now / 40.0).fract();
        let rows = ((b.h as f64) * prog) as usize;
        for j in (b.h - rows)..b.h {
            for i in 0..b.w {
                let q = (j * b.w + i) * 4;
                if b.px[q + 3] > 0 {
                    p.blk(ox + (i as f64 - b.w as f64 / 2.0) * S, oy + (b.h as f64 / 2.0 - j as f64) * S, S, [b.px[q] as f32 / 255.0, b.px[q + 1] as f32 / 255.0, b.px[q + 2] as f32 / 255.0]);
                }
            }
        }
        let line_y = oy + (b.h as f64 / 2.0 - (b.h - rows) as f64) * S;
        for s in 0..6 {
            let x = ox + (h(seed, (now * 12.0) as i64, s, 0xF2) - 0.5) * b.w as f64 * S;
            p.blk(x, line_y + 2.0, 2.0, fire[(s % 3) as usize]);
        }
    }
    // New drones forged, streaming from the foundry into the swarm.
    let (ox, oy) = (fx - 200.0, fy - 95.0);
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
    let tip = |s: i64| -> (f64, f64) {
        let (x, _, top, _) = spire(seed, s, barges);
        (x, top)
    };
    let _ = (ax, ay);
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
    // A strike, now and then: a bolt from the swarm down to one spire, its tip flaring.
    let (slot, t_in) = event(seed, now, 8.0, 20.0, 0xA7);
    if t_in < 0.45 {
        let s = (h(seed, slot, 0, 0xA8) * 6.0) as i64;
        let (tx, ty) = tip(s.min(5));
        let (half, mid) = blob(seed, -200.0, scale);
        let from = (-200.0 + 60.0 * h(seed, slot, 1, 0xA8), mid - half * 0.8);
        let mut prev = from;
        for i in 1..=12 {
            let u = i as f64 / 12.0;
            let jit = if i < 12 { (h(seed, slot * 31 + i, (now * 30.0) as i64, 0xA9) - 0.5) * 26.0 } else { 0.0 };
            let pnt = (from.0 + (tx - from.0) * u + jit, from.1 + (ty - from.1) * u);
            p.line(prev, pnt, 4.0, ion[0]);
            prev = pnt;
        }
        p.blk(tx, ty + 4.0, 12.0, ion[0]);
    }
    // ---- The Evolutionary Accelerator: fluid and specimens in the vats, the ring's pulse, the globes.
    p.light(lit(Work::Wheel));
    let (lx, ly) = LABS;
    let fluids = [crate::parts::VERDI[1], plasma[3], ion[2]];
    // (Each vat's fluid in its own palette's steps.)
    let fluid_pal: [[[f32; 3]; 3]; 3] = [[crate::parts::VERDI[0], crate::parts::VERDI[1], crate::parts::VERDI[2]], [plasma[3], plasma[4], plasma[5]], [ion[3], ion[4], ion[5]]];
    for vat in 0..3usize {
        let x = lx - 140.0 + vat as f64 * 50.0;
        let (w, ht) = (36.0, 80.0 + 14.0 * vat as f64);
        let level = ht * (0.82 + 0.04 * (now * 0.7 + vat as f64).sin());
        for j in 0..((level / 3.0) as i64) {
            for i in 0..11 {
                let (bx, by) = (x - w / 2.0 + 3.0 + i as f64 * 3.0, ly - 90.0 + j as f64 * 3.0);
                let lit_ = h(seed, i + (now * 2.0) as i64, j, 0x1C) > 0.85;
                p.blk(bx, by, 3.0, if lit_ { fluid_pal[vat][1] } else { fluid_pal[vat][2] });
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
    // A failed experiment, now and then: a vat flashes and vents its specimen up out of it.
    let (slot, t_in) = event(seed, now, 9.0, 22.0, 0x1F);
    if t_in < 1.5 {
        let vat = (h(seed, slot, 0, 0x20) * 3.0) as usize % 3;
        let x = lx - 140.0 + vat as f64 * 50.0;
        let ht = 80.0 + 14.0 * vat as f64;
        if t_in < 0.3 {
            for j in 0..((ht / 4.0) as i64) {
                p.blk(x, ly - 90.0 + j as f64 * 4.0, 30.0, times(fluids[vat], 1.8));
            }
        }
        let sp = p.v.to_screen(x, ly - 90.0 + ht * 0.5 + t_in * 80.0);
        crate::machines::draw_courier(&scr, sp, 750, (0.0, 1.0), lc, 1.0, &mut p.pos, &mut p.col);
        for q in 0..4 {
            p.blk(x + (q as f64 - 1.5) * 4.0, ly - 90.0 + ht + t_in * 30.0, 3.0, fluids[vat]);
        }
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
    // ---- Squads: ropes of drones crossing the swarm between the complexes. Each leg starts where
    // the last one ended (no jumps: 14 Dec, "no group teleporting"), the leader first and the rest
    // strung out behind it, each follower weaving round the line.
    p.light(1.0);
    let centres = [HOARD, GATEWAY, FORGE, ARCHIVE, LABS];
    // (A leg's end: the stop after `c`, never the same complex twice running.)
    let stop = |q: u64, c: i64| -> usize {
        let mut at = (h(seed, 0, q as i64, 0x501B) * 5.0) as usize % 5;
        let mut n = c.rem_euclid(1000);
        // (Walked from a fixed start so a stop depends only on the leg number.)
        let base = c - n;
        let mut k = base;
        while n > 0 {
            at = (at + 1 + (h(seed, k, q as i64, 0x501D) * 4.0) as usize) % 5;
            k += 1;
            n -= 1;
        }
        at
    };
    for q in 0..6u64 {
        let period = 10.0 + 5.0 * h(seed, q as i64, 0, 0x501A);
        let tt = now / period + h(seed, q as i64, 1, 0x501A) * 50.0;
        let cyc = tt.floor() as i64;
        let (sa, sb) = (stop(q, cyc), stop(q, cyc + 1));
        let (a, b) = (centres[sa], centres[sb]);
        let u = tt.fract();
        let bend = 70.0 * (h(seed, cyc, q as i64, 0x501E) - 0.5) * 2.0;
        for d in 0..40u64 {
            // The leader leaves at once; each follower a little later, and they bunch at the end.
            let ud = ((u * 1.35 - d as f64 * 0.009) / 1.0).clamp(0.0, 1.0);
            let e = ud * ud * (3.0 - 2.0 * ud);
            let side = (e * std::f64::consts::PI).sin();
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let (nx, ny) = (-dy / len, dx / len);
            let weave = (3.0 + 5.0 * h(seed, d as i64, q as i64, 0x501C)) * (now * 2.3 + d as f64 * 0.7).sin() * side.max(0.15);
            let (x, y) = (a.0 + dx * e + nx * (bend * side + weave), a.1 + dy * e + ny * (bend * side + weave));
            pt.paint(&mut p.pos, &mut p.col, members, 400_000 + q * 100 + d, if d == 0 || d % 9 == 0 { 3 } else { 2 }, 2, x / S, y / S, (dx / len, dy / len));
        }
    }
    // ---- The homecoming (the art director's A1): the swarm back from its run comes in at the mass's
    // right tip, where the trip's arc left off, as a rope whose followers corkscrew round its line,
    // and goes into the body; a bulge runs out along the top; the newest barge leaves the rope with
    // the haul and docks in the Hoard.
    if let Some(b) = art.beat {
        let el = now - b;
        if (0.0..crate::home::BEAT_S).contains(&el) {
            let hwid = 370.0 * scale;
            let n = (160.0 + 60.0 * (art.beat_haul / 1e8).max(1.0).log10()).min(420.0) as u64;
            let head = 760.0 * (1.0 - (1.0 - (el / 2.6).min(1.0)).powi(2)) + 8.0 * (el - 2.6).max(0.0);
            for d in 0..n {
                let sp = head - d as f64 * 1.6;
                if sp < 0.0 {
                    break;
                }
                let x = 980.0 - sp;
                let (half, mid) = blob(seed, x, scale);
                // (Gone only inside the body: well within its outline.)
                if x < hwid * 0.6 && half > 30.0 {
                    continue;
                }
                let ph = d as f64 * 0.7 + el * 3.0;
                let y = mid + 4.0 * (x / 60.0).sin() + (5.0 + (d % 5) as f64) * ph.sin();
                pt.paint(&mut p.pos, &mut p.col, members, 600_000 + d, if d % 6 == 0 { 2 } else { 0 }, 2, x / S, y / S, (-1.0, 0.2 * ph.cos()));
            }
            // The bulge: two humps out along the top from where the rope went in.
            if el > 1.6 {
                let amp0 = (2.0 + 2.0 * (art.beat_haul / 1e7).max(1.0).log10()).round().clamp(3.0, 8.0) * 3.0;
                let dist = (el - 1.6) * 60.0;
                for side in [-1.0f64, 1.0] {
                    let c = hwid * 0.55 + side * dist;
                    let width = 30.0 * (1.0 + dist / 80.0);
                    let amp = (amp0 * 30.0 / width).max(3.0);
                    let mut x = c - width;
                    while x < c + width {
                        let (half, mid) = blob(seed, x, scale);
                        if half > 0.0 {
                            let t = 1.0 - ((x - c) / width).abs();
                            let top = mid + half;
                            let mut q = 0.0;
                            while q < amp * t {
                                let kk = ((x * 3.0) as i64) * 100 + q as i64;
                                if h(seed, kk, 1, 0x5B0) < 0.6 {
                                    pt.paint(&mut p.pos, &mut p.col, members, 650_000 + (kk as u64 & 0xFFFF), 0, 2, x / S, (top + q) / S, (side, 0.0));
                                }
                                q += 3.0;
                            }
                        }
                        x += 3.0;
                    }
                }
            }
            // The haul's barge: out of the rope, round to its bay in the Hoard.
            if el > 1.2 && n_barges > 0 {
                let i = n_barges.min(barges.len()) - 1;
                let u = ((el - 1.2) / (crate::home::BEAT_S - 1.2)).clamp(0.0, 1.0);
                let e = u * u * (3.0 - 2.0 * u);
                let bay = bay(i, barges);
                let start = (hwid * 0.7, blob(seed, hwid * 0.7, scale).1 + 40.0);
                let (x, y) = (start.0 + (bay.0 - start.0) * e, start.1 + (bay.1 - start.1) * e + 90.0 * (e * (1.0 - e) * 4.0));
                p.light(lit(Work::Hoard));
                barge_scaled(p, &barges[i], x, y, HOARD_K, false, crate::lights::Lights::glimmer(now, 77), lc);
            }
        }
    }
}

/// When the next of a complex's events comes (a random 8-25 s apart, from the seed): which one
/// it is and how long since it began (s).
fn event(seed: u64, now: f64, lo: f64, hi: f64, salt: u64) -> (i64, f64) {
    // (Slots of `hi` s, each with its event at a random time in it.)
    let at_of = |slot: i64| slot as f64 * hi + (hi - lo) * h(seed, slot, 0, salt);
    let mut slot = (now / hi).floor() as i64;
    // (Before this slot's event: the last one's, long over.)
    if now < at_of(slot) {
        slot -= 1;
    }
    (slot, now - at_of(slot))
}

/// The furnace ship's picture (furnace_ship.rs) laid at world (x, y), `cell` metres a cell, its
/// furnace glowing.
fn furnace(pen: &mut Pen, seed: u64, x: f64, y: f64, cell: f64) {
    let (px, lamp) = crate::furnace_ship::picture(seed);
    let (w, h) = (crate::furnace_ship::W, crate::furnace_ship::H);
    for j in 0..h {
        for i in 0..w {
            let q = (j * w + i) * 4;
            let (wx, wy) = (x + (i as f64 - w as f64 / 2.0) * cell, y + (h as f64 / 2.0 - j as f64) * cell);
            if lamp[q + 3] > 0 {
                pen.blk(wx, wy, cell, [lamp[q] as f32 / 255.0, lamp[q + 1] as f32 / 255.0, lamp[q + 2] as f32 / 255.0]);
            } else if px[q + 3] > 0 {
                pen.blk(wx, wy, cell, [px[q] as f32 / 255.0, px[q + 1] as f32 / 255.0, px[q + 2] as f32 / 255.0]);
            }
        }
    }
}

/// A barge at `k` times its home size.
#[allow(clippy::too_many_arguments)]
fn barge_scaled(pen: &mut Pen, b: &Barge, x: f64, y: f64, k: f64, flip: bool, lamp: f32, lc: [f32; 3]) {
    let cell = S * k;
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
