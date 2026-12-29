//! The sky behind everything: a field of stars and a faint haze, made once
//! and tiled across the window. Space is infinitely far away, so it moves a
//! twentieth of what the camera moves on screen: a gentle parallax. Zooming in
//! place moves it not at all (Benjamin, 22 Dec: "zooming in and out also
//! rapidly scrolls the space background. it should be a gentle parallax at
//! best": it slid with the camera's angle round the body, which swings wildly
//! near the middle of a small body).
use crate::view::View;
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use dft_sim::noise::{hash, unit};

/// The star image's size (it repeats).
const SIZE: u32 = 1024;
/// The share of the camera's movement on screen the sky makes, and the most it
/// slides in a frame (pixels: a jump, Home or a new body, barely moves it).
const PARALLAX: f64 = 0.05;
const MOST_PX: f64 = 3.0;

pub struct StarsPlugin;

impl Plugin for StarsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, follow);
    }
}

#[derive(Component)]
struct Sky;

/// The galaxy's sky for this body (galaxy.rs), made on its own thread at the start; until it is
/// ready, the old starfield shows. Then the window onto it: where it began (texels: the most
/// interesting place there is from here), and how it turns.
#[derive(Resource)]
struct Galactic {
    ready: std::sync::Arc<std::sync::Mutex<Option<(Vec<u8>, (f64, f64))>>>,
    shown: bool,
    start: (f64, f64),
    turn: Turn,
    /// How far it has turned (texels along the band), and the game clock last frame.
    turned: f64,
    clock: Option<f64>,
}

/// The sky turning as the run goes (Benjamin, 29 Dec: "slowly rotate the galaxy background as the
/// run progresses. the rate of which should be a little faster for smaller objects than larger
/// ones ... make the axis of rotation have some randomness but generally follow the galactic
/// disc"): along the band (the panorama's rows, its pole near the galaxy's), a slow swing across
/// it and a slow roll of the whole sky on screen, each body its own.
#[derive(Clone, Copy)]
struct Turn {
    /// Texels a game second along the band.
    rate: f64,
    /// The swing across the band: texels, and its period (game s).
    swing: (f64, f64),
    /// The roll on screen: its middle and swing (radians), and its period (game s).
    roll: (f64, f64, f64),
    phase: f64,
}

impl Turn {
    fn for_body(seed: u64, radius_m: f64) -> Turn {
        let u = |k: i64| unit(hash(seed, k, 3, 0x7E57));
        // (Degrees a minute: about 6 on a 500 m body, 11 on a pebble, 4 on a 5 km one.)
        let deg_min = (6.0 * (500.0 / radius_m.max(1.0)).powf(0.2)).clamp(2.5, 12.0) * (0.8 + 0.4 * u(1));
        let per_deg = crate::galaxy::W as f64 / 360.0;
        let sign = if u(2) < 0.5 { 1.0 } else { -1.0 };
        Turn {
            rate: sign * deg_min / 60.0 * per_deg,
            swing: ((3.0 + 6.0 * u(3)) * per_deg, 240.0 + 300.0 * u(4)),
            roll: ((u(5) - 0.5) * 0.9, (0.04 + 0.08 * u(6)), 300.0 + 400.0 * u(7)),
            phase: std::f64::consts::TAU * u(8),
        }
    }
}

/// Screen pixels a texel of the galaxy's sky (its chunky look).
const TEXEL_PX: f64 = 2.0;

/// Space behind the body is never jet black (Benjamin, 26 Nov): a dark
/// nebula in the body's own air colour (or a cold violet for an airless
/// one) with a fainter warm drift, stronger with glamour.
fn make(seed: u64, tint: [u8; 3], glamour: f64) -> Vec<u8> {
    let n = SIZE as usize;
    let mut px = vec![0u8; n * n * 4];
    // A faint haze: soft noise on a lattice that wraps at the image's edge,
    // two octaves, so the repeat never shows a seam.
    let wrap_noise = |seed: u64, period: i64, x: f64, y: f64| -> f64 {
        let (xi, yi) = (x.floor() as i64, y.floor() as i64);
        let (tx, ty) = (x - xi as f64, y - yi as f64);
        let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
        let at = |i: i64, j: i64| unit(hash(seed, i.rem_euclid(period), j.rem_euclid(period), 9));
        let top = at(xi, yi) + (at(xi + 1, yi) - at(xi, yi)) * sx;
        let bot = at(xi, yi + 1) + (at(xi + 1, yi + 1) - at(xi, yi + 1)) * sx;
        top + (bot - top) * sy
    };
    for y in 0..n {
        for x in 0..n {
            let (fx, fy) = (x as f64 / n as f64, y as f64 / n as f64);
            let h1 = wrap_noise(seed ^ 0x51, 5, fx * 5.0, fy * 5.0);
            let h2 = wrap_noise(seed ^ 0x52, 13, fx * 13.0, fy * 13.0);
            let h3 = wrap_noise(seed ^ 0x53, 31, fx * 31.0, fy * 31.0);
            let w1 = wrap_noise(seed ^ 0x54, 4, fx * 4.0, fy * 4.0);
            let haze = ((h1 * 0.6 + h2 * 0.3 + h3 * 0.1) - 0.42).max(0.0) * 1.9;
            let warm = ((w1 * 0.7 + h3 * 0.3) - 0.55).max(0.0) * 2.0;
            let k = (0.10 + 0.16 * glamour) * haze;
            let kw = (0.04 + 0.08 * glamour) * warm;
            let o = (y * n + x) * 4;
            px[o] = (8.0 + tint[0] as f64 * k + 150.0 * kw).min(255.0) as u8;
            px[o + 1] = (9.0 + tint[1] as f64 * k + 80.0 * kw).min(255.0) as u8;
            px[o + 2] = (15.0 + tint[2] as f64 * k + 70.0 * kw).min(255.0) as u8;
            px[o + 3] = 255;
        }
    }
    // Stars: mostly dim specks, a few brighter, the odd one tinted.
    for k in 0..2600u64 {
        let h = hash(seed ^ 0x57A2, k as i64, 0, 3);
        let (x, y) = ((unit(h) * n as f64) as usize, (unit(hash(h, 1, 0, 0)) * n as f64) as usize);
        let b = unit(hash(h, 2, 0, 0)).powi(5);
        let lum = 70.0 + 185.0 * b;
        let tint = unit(hash(h, 3, 0, 0));
        let (r, g, bl) = if tint < 0.1 { (1.0, 0.82, 0.7) } else if tint < 0.2 { (0.75, 0.85, 1.0) } else { (0.95, 0.95, 1.0) };
        let mut put = |x: usize, y: usize, f: f64| {
            let o = ((y % n) * n + (x % n)) * 4;
            px[o] = px[o].max((lum * r * f) as u8);
            px[o + 1] = px[o + 1].max((lum * g * f) as u8);
            px[o + 2] = px[o + 2].max((lum * bl * f) as u8);
        };
        put(x, y, 1.0);
        // The brightest get a soft cross.
        if b > 0.35 {
            for (dx, dy) in [(1, 0), (n - 1, 0), (0, 1), (0, n - 1)] {
                put(x + dx, y + dy, 0.35);
            }
        }
    }
    px
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, body: Res<crate::Body>) {
    let mut img = Image::new(Extent3d { width: SIZE, height: SIZE, depth_or_array_layers: 1 }, TextureDimension::D2, make(body.0.spec.seed, sky_tint(&body.0), body.0.spec.glamour.unwrap_or(0.0).clamp(0.0, 1.0)), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::Repeat, ..ImageSamplerDescriptor::nearest() });
    let h = images.add(img);
    commands.spawn((Sprite { image: h, custom_size: Some(Vec2::splat(SIZE as f32)), rect: Some(Rect::new(0.0, 0.0, SIZE as f32, SIZE as f32)), ..default() }, Transform::from_xyz(0.0, 0.0, -500.0), Sky));
    // The galaxy's sky, made off the main thread (a fraction of a second; DFT_OLD_SKY=1 keeps the
    // old starfield).
    let ready = std::sync::Arc::new(std::sync::Mutex::new(None));
    let seed = body.0.spec.seed;
    // (The band at half in a run: against it at full, ships and haulers read as black cut-outs;
    // Benjamin, 23 Dec: "lets first dim the galactic dust lanes by 50 percent while in a run".)
    let band = crate::tune::screen("sky_band_run", 0.5);
    if std::env::var_os("DFT_OLD_SKY").is_none() {
        let r = ready.clone();
        std::thread::spawn(move || {
            let px = crate::galaxy::sky(crate::galaxy::current(), seed, band);
            let at = crate::galaxy::interesting(&px);
            *r.lock().unwrap() = Some((px, at));
        });
    }
    let turn = Turn::for_body(seed, body.0.radius);
    commands.insert_resource(Galactic { ready, shown: false, start: crate::galaxy::view_start(crate::galaxy::current(), seed), turn, turned: 0.0, clock: None });
}

#[allow(clippy::too_many_arguments)]
fn follow(view: Res<View>, mut q: Query<(&mut Sprite, &mut Transform), With<Sky>>, mut last: Local<Option<(f64, f64)>>, mut off: Local<(f64, f64)>, mut gal: ResMut<Galactic>, mut images: ResMut<Assets<Image>>, fleet: Res<crate::drones::Fleet>, time: Res<Time<Real>>) {
    let Ok((mut sprite, mut tf)) = q.single_mut() else { return };
    let (w, h) = (view.w as f32, view.h as f32);
    // The galaxy's sky, once made: in place of the old starfield, looking at the most interesting
    // place there is from here.
    let made = if gal.shown { None } else { gal.ready.lock().unwrap().take() };
    if let Some((px, at)) = made {
        gal.start = at;
        let mut img = Image::new(Extent3d { width: crate::galaxy::W as u32, height: crate::galaxy::H as u32, depth_or_array_layers: 1 }, TextureDimension::D2, px, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
        img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor { address_mode_u: ImageAddressMode::Repeat, address_mode_v: ImageAddressMode::ClampToEdge, ..ImageSamplerDescriptor::nearest() });
        sprite.image = images.add(img);
        gal.shown = true;
    }
    // (The camera's move since the last frame, in screen pixels at the zoom now.)
    if let Some((x0, y0)) = *last {
        let mpp = view.mpp.max(1e-9);
        let (dx, dy) = ((view.x - x0) / mpp * PARALLAX, (view.y - y0) / mpp * PARALLAX);
        off.0 += dx.clamp(-MOST_PX, MOST_PX);
        off.1 -= dy.clamp(-MOST_PX, MOST_PX);
    }
    *last = Some((view.x, view.y));
    sprite.custom_size = Some(Vec2::new(w, h));
    tf.rotation = Quat::IDENTITY;
    if gal.shown {
        // Turning with the game's clock (no faster than three times the real one: at 10x the sky
        // still drifts), along the band, swinging across it and rolling on screen.
        let t = fleet.clock;
        let dt = gal.clock.map_or(0.0, |c| (t - c).clamp(0.0, 3.0 * time.delta_secs_f64()));
        gal.clock = Some(t);
        let tn = gal.turn;
        gal.turned += tn.rate * dt;
        let swing = tn.swing.0 * (std::f64::consts::TAU * t / tn.swing.1 + tn.phase).sin();
        let roll = tn.roll.0 + tn.roll.1 * (std::f64::consts::TAU * t / tn.roll.2 + tn.phase * 1.7).sin();
        // (Rolled, the window is a square as wide as the screen's diagonal, so no corner shows.)
        let side = (w.hypot(h) + 4.0) as f64;
        sprite.custom_size = Some(Vec2::splat(side as f32));
        tf.rotation = Quat::from_rotation_z(roll as f32);
        // A window onto the panorama, a texel two screen pixels, the parallax in texels.
        let (tw, th) = (side / TEXEL_PX, side / TEXEL_PX);
        let x0 = gal.start.0 + gal.turned + off.0 / TEXEL_PX - tw / 2.0;
        let y0 = (gal.start.1 + swing + off.1 / TEXEL_PX - th / 2.0).clamp(0.0, (crate::galaxy::H as f64 - th).max(0.0));
        let x0 = x0.rem_euclid(crate::galaxy::W as f64);
        sprite.rect = Some(Rect::new(x0 as f32, y0 as f32, (x0 + tw) as f32, (y0 + th) as f32));
    } else {
        let (ox, oy) = ((off.0.rem_euclid(SIZE as f64)) as f32, (off.1.rem_euclid(SIZE as f64)) as f32);
        sprite.rect = Some(Rect::new(ox, oy, ox + w, oy + h));
    }
}

/// The nebula's colour: the body's air, or a cold violet with none.
fn sky_tint(p: &dft_sim::planet::Planet) -> [u8; 3] {
    let a = p.palette.atmosphere;
    if p.spec.atmosphere_m > 0.0 && a.iter().map(|&c| c as u32).sum::<u32>() > 60 { a } else { [96, 84, 160] }
}
