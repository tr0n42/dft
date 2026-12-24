//! The furnace ship on screen (Benjamin, 22 Dec 2026: "Build a furnace module that will sit on
//! top of a small fuel storage ship that can burn the fuel it has to create enough power to feed
//! the swarm"; dft-sim units/furnace.rs is its numbers).
//!
//! A squat fuel tanker riding in the mother swarm, a furnace module bolted on its back: a
//! ribbed firebox whose mouth and slits glow with its draw, two stacks throwing blocky smoke, a
//! sight glass along the tank lit to the fuel in it. It comes down from orbit with the swarm
//! (its arrival), and fuel couriers fly to its intake from the nearest cargo ship's hatch, as
//! fast as it burns (nothing from nowhere: docs/claude-memory, a launch and a landing each).
//! All in 1 m blocks, its glow a lamp layer as the cargo ships' lamps are.
use crate::Run;
use bevy::prelude::*;

pub struct FurnaceShipPlugin;

impl Plugin for FurnaceShipPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, draw);
    }
}

/// Its picture: W x H metres, top row first.
pub(crate) const W: usize = 26;
pub(crate) const H: usize = 18;
/// Seconds a fuel courier takes from a cargo ship's hatch to its intake.
const COURIER_S: f64 = 5.0;
/// Fuel couriers launched a second at full draw.
const COURIERS_PER_S: f64 = 0.6;

#[derive(Component)]
struct FurnacePart;

struct Courier {
    id: u32,
    t0: f64,
    from: (f64, f64),
}

#[derive(Resource)]
struct Furnace {
    hull: Option<(Entity, Entity, Handle<Image>, Handle<Image>)>,
    smoke: crate::rects::RectLayer,
    couriers: Vec<Courier>,
    owed: f64,
    last_t: f64,
    next_id: u32,
    /// Its finished picture and the order its blocks come off in when it is broken down (the
    /// swarm leaving, dft-sim units/exit.rs), and how many are on.
    pic: Vec<u8>,
    order: Vec<u32>,
    shown: usize,
}

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<crate::rects::RectMaterial>>, mut buffers: ResMut<Assets<bevy::render::storage::ShaderBuffer>>) {
    let smoke = crate::rects::RectLayer::new(&mut commands, &mut meshes, &mut materials, &mut buffers, crate::swarmview::Z_INSIDE - 0.012, 1.0 / 16.0);
    commands.insert_resource(Furnace { hull: None, smoke, couriers: Vec::new(), owed: 0.0, last_t: -1.0, next_id: 0, pic: Vec::new(), order: Vec::new(), shown: usize::MAX });
}

fn grain(x: usize, y: usize, salt: u64) -> f64 {
    crate::rnd::unit(salt, (y * 977 + x) as u64)
}

/// Its picture and its lamp layer (RGBA, top row first): the tank below, the furnace above.
pub(crate) fn picture(seed: u64) -> (Vec<u8>, Vec<u8>) {
    let mut px = vec![0u8; W * H * 4];
    let mut lamp = vec![0u8; W * H * 4];
    let put = |buf: &mut Vec<u8>, x: usize, y: usize, c: [u8; 3]| {
        let i = (y * W + x) * 4;
        buf[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
    };
    let shade = |base: [u8; 3], x: usize, y: usize, k: f64| {
        let n = 0.85 + 0.3 * grain(x, y, seed) * k;
        [(base[0] as f64 * n).min(255.0) as u8, (base[1] as f64 * n).min(255.0) as u8, (base[2] as f64 * n).min(255.0) as u8]
    };
    let steel = [74, 78, 80];
    let dark = [38, 40, 42];
    let rust = [96, 70, 52];
    let iron = [58, 56, 54];
    for y in 0..H {
        for x in 0..W {
            // The tank: rows 9..17, its ends chamfered, ribs every four metres, a keel.
            if y >= 9 {
                let inset = match y {
                    9 => 3,
                    10 => 1,
                    17 => 2,
                    _ => 0,
                };
                if x < inset || x >= W - inset {
                    continue;
                }
                let rib = x % 4 == 1;
                let c = if y == 17 { dark } else if rib { iron } else if y == 9 || y == 10 { steel } else if grain(x, y, seed ^ 5) < 0.08 { rust } else { steel };
                put(&mut px, x, y, shade(c, x, y, 1.0));
                // The sight glass along it (row 13), lit to the fuel (the lamp layer).
                if y == 13 && (4..W - 4).contains(&x) && !rib {
                    put(&mut px, x, y, [30, 22, 12]);
                    put(&mut lamp, x, y, [230, 150, 40]);
                }
                // The intake: a dark maw in the middle of the keel.
                if y >= 15 && (11..15).contains(&x) {
                    put(&mut px, x, y, [14, 13, 12]);
                }
                continue;
            }
            // The furnace module: rows 3..8, columns 6..19, plated and ribbed.
            if (3..9).contains(&y) && (6..20).contains(&x) {
                let edge = x == 6 || x == 19 || y == 3;
                let rib = (x - 6) % 3 == 0;
                let c = if edge { dark } else if rib { iron } else if grain(x, y, seed ^ 11) < 0.15 { rust } else { [64, 60, 58] };
                put(&mut px, x, y, shade(c, x, y, 1.2));
                // Its mouth (rows 5-6, columns 9..16) and the slits between its ribs (row 7).
                if (5..7).contains(&y) && (9..17).contains(&x) {
                    put(&mut px, x, y, [26, 12, 6]);
                    put(&mut lamp, x, y, if y == 5 { [255, 190, 70] } else { [255, 120, 30] });
                } else if y == 7 && !rib && !edge {
                    put(&mut lamp, x, y, [200, 80, 20]);
                }
                continue;
            }
            // Two stacks (columns 8-9 and 16-17), rows 0..3, their tips glowing.
            if y < 3 && ((8..10).contains(&x) || (16..18).contains(&x)) {
                put(&mut px, x, y, shade(dark, x, y, 1.0));
                if y == 0 {
                    put(&mut lamp, x, y, [255, 110, 30]);
                }
            }
        }
    }
    (px, lamp)
}

fn image(px: Vec<u8>) -> Image {
    let mut img = Image::new(bevy::render::render_resource::Extent3d { width: W as u32, height: H as u32, depth_or_array_layers: 1 }, bevy::render::render_resource::TextureDimension::D2, px, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default());
    img.sampler = bevy::image::ImageSampler::nearest();
    img
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut commands: Commands,
    mut fs: ResMut<Furnace>,
    mut images: ResMut<Assets<Image>>,
    run: Option<Res<Run>>,
    view: Res<crate::view::View>,
    swarm: Res<crate::swarmview::SwarmNow>,
    body: Res<crate::Body>,
    lights: Res<crate::lights::Lights>,
    time: Res<Time<Real>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<crate::rects::RectMaterial>>,
    mut buffers: ResMut<Assets<bevy::render::storage::ShaderBuffer>>,
    mut q: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<FurnacePart>>,
) {
    let Some(run) = run else { return };
    let (furnace, t, bunker, exit) = {
        let out = run.0.out.lock();
        (out.stats.furnace, out.stats.time, out.stats.fuel_els.len(), out.stats.exit.clone())
    };
    let sh = swarm.0;
    let arr = swarm.1;
    let real = time.elapsed_secs_f64();
    let hide = |q: &mut Query<(&mut Transform, &mut Sprite, &mut Visibility), With<FurnacePart>>| {
        for (_, _, mut v) in q.iter_mut() {
            *v = Visibility::Hidden;
        }
    };
    let Some((draw_share, _el)) = furnace else {
        hide(&mut q);
        return;
    };
    // (Broken down and gone: dft-sim units/exit.rs.)
    let scrap_t0 = exit.scrap.iter().find(|x| x.0 == 2).map(|x| x.2);
    if !sh.exists() || exit.phase >= 3 {
        hide(&mut q);
        fs.couriers.clear();
        fs.smoke.send(crate::rects::blocks(&[], &[], 1.0, 1.0 / 16.0), &mut meshes, &mut materials, &mut buffers);
        return;
    }
    if fs.hull.is_none() {
        let (px, lamp) = picture(body.0.spec.seed ^ 0xF0E1);
        // (The order its blocks come off: from the edges in, a little shuffled.)
        let mut o: Vec<(f64, u32)> = (0..W * H)
            .filter(|&i| px[i * 4 + 3] > 0)
            .map(|i| {
                let (x, y) = ((i % W) as f64 + 0.5 - W as f64 / 2.0, (i / W) as f64 + 0.5 - H as f64 / 2.0);
                (-((x / (W as f64 / 2.0)).powi(2) + (y / (H as f64 / 2.0)).powi(2)).sqrt() + 0.4 * grain(i % W, i / W, 77), i as u32)
            })
            .collect();
        o.sort_by(|a, b| a.0.total_cmp(&b.0));
        fs.order = o.into_iter().rev().map(|e| e.1).collect();
        fs.pic = px.clone();
        let (ih, il) = (images.add(image(px)), images.add(image(lamp)));
        let hull = commands.spawn((Sprite { image: ih.clone(), custom_size: Some(Vec2::ONE), ..default() }, Transform::from_xyz(0.0, 0.0, crate::swarmview::Z_INSIDE), Visibility::Hidden, FurnacePart)).id();
        let glow = commands.spawn((Sprite { image: il.clone(), custom_size: Some(Vec2::ONE), ..default() }, Transform::from_xyz(0.0, 0.0, crate::swarmview::Z_INSIDE + 0.001), Visibility::Hidden, FurnacePart)).id();
        fs.hull = Some((hull, glow, ih, il));
    }
    let (hull, glow, ih, il) = fs.hull.clone().unwrap();
    if let Some(t0) = scrap_t0 {
        let qq = (1.0 - (t - t0) / exit.scrap_each_s.max(0.5)).clamp(0.0, 1.0);
        let n = fs.order.len();
        let due = (qq * n as f64).round() as usize;
        if due != fs.shown {
            fs.shown = due;
            let lc = lights.rgb();
            let spark = [(lc[0] * 255.0) as u8, (lc[1] * 255.0) as u8, (lc[2] * 255.0) as u8, 255];
            let mut px = vec![0u8; W * H * 4];
            for (j, &i) in fs.order.iter().take(due).enumerate() {
                let i = i as usize * 4;
                if j + 8 >= due {
                    px[i..i + 4].copy_from_slice(&spark);
                } else {
                    px[i..i + 4].copy_from_slice(&fs.pic[i..i + 4]);
                }
            }
            if let Some(mut img) = images.get_mut(&ih) {
                img.data = Some(px);
            }
            if let Some(mut img) = images.get_mut(&il) {
                img.data = Some(vec![0u8; W * H * 4]);
            }
        }
    }
    // Where it rides: toward one end of the swarm, in its upper part, bobbing; coming down from
    // orbit with the swarm while it streams in.
    let a = sh.centre - 0.45 * sh.half.min(std::f64::consts::PI);
    let (mid, _) = sh.at(a);
    let mut rr = mid + sh.h * 0.35 + (real * 0.11).sin() * 1.2;
    if arr.active && arr.phase <= 1 {
        let p = if arr.phase == 0 { 0.0 } else { ((t - arr.since) / arr.stream_s.max(1.0)).clamp(0.0, 1.0) };
        let far = crate::energy_art::spawn_r().unwrap_or(mid + 600.0).max(mid + 100.0);
        rr += (far - rr) * (1.0 - p) * (1.0 - p);
    }
    let (x, y) = (a.cos() * rr, a.sin() * rr);
    let turn = a - std::f64::consts::FRAC_PI_2;
    let (ca, sa) = (turn.cos(), turn.sin());
    let to_world = |lx: f64, ly: f64| (x + lx * ca - ly * sa, y + lx * sa + ly * ca);
    // (Its intake: the middle of the keel; its stacks' tips.)
    let intake = to_world(0.0, -(H as f64) * 0.5 + 1.0);
    let stacks = [to_world(-4.0, H as f64 * 0.5), to_world(4.0, H as f64 * 0.5)];
    let v = *view;
    // Fuel couriers: launched from the nearest cargo ship's hatch as fast as it burns, each
    // flying to the intake and going in behind the hull.
    let dt = if fs.last_t < 0.0 { 0.0 } else { (t - fs.last_t).clamp(0.0, 5.0) };
    fs.last_t = t;
    let docked = !(arr.active && arr.phase < 4) && exit.phase == 0;
    if docked && bunker > 0 {
        fs.owed += dt * COURIERS_PER_S * draw_share as f64;
        while fs.owed >= 1.0 {
            fs.owed -= 1.0;
            if let Some(from) = crate::energy_art::cargo_nearest(intake) {
                let id = fs.next_id;
                fs.next_id = fs.next_id.wrapping_add(1);
                fs.couriers.push(Courier { id, t0: t, from });
            }
        }
    }
    fs.couriers.retain(|c| t < c.t0 + COURIER_S);
    // What may show (cull.rs): the ship, its smoke, and its couriers' lanes.
    let mut bx = crate::cull::Aabb::around((x, y), W as f64 + 12.0);
    for c in &fs.couriers {
        bx.add(c.from);
    }
    let seen = crate::cull::Cull::new(&v).sees(&bx);
    let px_per_m = (1.0 / v.mpp) as f32;
    let size = Vec2::new((W as f32 * px_per_m).max(2.0), (H as f32 * px_per_m).max(2.0));
    let s = v.to_screen(x, y);
    let flicker = 0.85 + 0.15 * ((real * 9.0).sin() * (real * 5.3).cos()) as f32;
    for (e, is_lamp) in [(hull, false), (glow, true)] {
        let Ok((mut tf, mut sprite, mut vis)) = q.get_mut(e) else { continue };
        let want = if seen { Visibility::Visible } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
        if !seen {
            continue;
        }
        tf.translation = Vec3::new(s.x.round(), s.y.round(), crate::swarmview::Z_INSIDE + if is_lamp { 0.001 } else { 0.0 });
        tf.rotation = Quat::from_rotation_z(turn as f32);
        sprite.custom_size = Some(size);
        sprite.color = if is_lamp { Color::srgb(1.0, 1.0, 1.0).with_alpha((0.2 + 0.8 * draw_share * flicker).clamp(0.0, 1.0)) } else { Color::srgb(0.82, 0.84, 0.83) };
    }
    let (mut kp, mut kc): (Vec<[f32; 3]>, Vec<[f32; 4]>) = (Vec::new(), Vec::new());
    if seen {
        let mark = |pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, p: Vec2, hh: f32, c: [f32; 4]| {
            pos.extend_from_slice(&[[p.x - hh, p.y - hh, 0.0], [p.x + hh, p.y - hh, 0.0], [p.x + hh, p.y + hh, 0.0], [p.x - hh, p.y - hh, 0.0], [p.x + hh, p.y + hh, 0.0], [p.x - hh, p.y + hh, 0.0]]);
            col.extend_from_slice(&[c; 6]);
        };
        // Smoke: blocks rising from each stack and shrinking as they go (hard-edged, never faded).
        if draw_share > 0.02 {
            let up = (a.cos(), a.sin());
            for (si, tip) in stacks.iter().enumerate() {
                for k in 0..6 {
                    let age = (real * (0.35 + 0.3 * draw_share as f64) + k as f64 / 6.0 + si as f64 * 0.37).fract();
                    let drift = ((k as f64 * 1.7 + si as f64) * 2.1).sin() * 2.0 * age;
                    let (wx, wy) = (tip.0 + up.0 * age * 10.0 - up.1 * drift, tip.1 + up.1 * age * 10.0 + up.0 * drift);
                    let sz = ((1.6 - 1.2 * age) as f32 * px_per_m * 0.5).max(0.6);
                    let g = (0.26 + 0.12 * (1.0 - age)) as f32;
                    mark(&mut kp, &mut kc, v.to_screen(wx, wy), sz, [g, g * 0.97, g * 0.94, 1.0]);
                }
            }
        }
        // The couriers, from the hatch to the intake on a shallow arc (drawn behind the hull,
        // so each goes in behind it).
        let scr = crate::machines::Screen::from(&v);
        let lc = lights.rgb();
        for c in &fs.couriers {
            let u = ((t - c.t0) / COURIER_S).clamp(0.0, 1.0);
            let e = u * u * (3.0 - 2.0 * u);
            let (dx, dy) = (intake.0 - c.from.0, intake.1 - c.from.1);
            let len = dx.hypot(dy).max(1.0);
            let bow = (u * std::f64::consts::PI).sin() * len * 0.15;
            let (nx, ny) = (-dy / len, dx / len);
            let p = (c.from.0 + dx * e + nx * bow, c.from.1 + dy * e + ny * bow);
            let sp = v.to_screen(p.0, p.1);
            crate::machines::draw_courier(&scr, sp, c.id, ((dx / len) as f32, (dy / len) as f32), lc, 0.6, &mut kp, &mut kc);
        }
    }
    let layer = crate::rects::blocks(&kp, &kc, 1.0, 1.0 / 16.0);
    fs.smoke.send(layer, &mut meshes, &mut materials, &mut buffers);
}
