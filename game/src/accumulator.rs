//! The Accumulator on screen (the simulation's units/accumulator.rs): the
//! swarm's energy converter, a 200 m four-legged biomechanical walker.
//!
//! Its body is painted once, in the machine palette, into a picture of 1 m
//! blocks and drawn as one sprite, eased to the slope between its feet
//! (never in steps: the art critic, 15 Dec). One body, not a back crowded
//! with devices (the art and cinematic critics' shared challenge): a shell of
//! plates over pale ribs, its furnace a belly glowing through the gaps
//! between the ribs (the glow rising with its buffer: the body is the
//! gauge), horn-like stacks at its rear pouring smoke, a heart socket in its
//! back where the higher devices are grown in turn, a low head with a maw.
//! Each frame: its four plated legs (a stride at a time, from the
//! simulation: lift slow, plant fast), the glow, the stacks' fire, its
//! couriers (fuel down to the maw in winding strands, glowing cells up from
//! its back), and the light it throws on the ground.

use crate::machines::{lin, Metal, Raster, Screen};
use bevy::prelude::*;
use std::collections::HashMap;

pub struct AccumulatorPlugin;

impl Plugin for AccumulatorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AccSprites>().add_systems(Update, place);
    }
}

/// Its length and height (m: the picture's size), how far its belly rides
/// over its feet, and its legs' two lengths.
pub const LEN: usize = 200;
const H: usize = 96;
const BELLY_M: f64 = 26.0;
const THIGH_M: f32 = 20.0;
const SHIN_M: f32 = 20.0;

/// A painted body: its picture (sRGB bytes, top row first) and where its
/// live parts are, in metres from the picture's middle (x forward, y up).
pub struct Design {
    pub px: Vec<u8>,
    pub gaps: Vec<(i32, i32)>,
    pub stacks: Vec<(f32, f32)>,
    pub hips: [(f32, f32); 4],
    pub maw: (f32, f32),
    pub hatch: (f32, f32),
    pub heart: (i32, i32, i32, i32),
    pub eyes: [(i32, i32); 2],
}

fn grain(x: usize, y: usize) -> f32 {
    crate::rnd::unit(((x as u64) << 20) ^ y as u64, 0xACC) as f32
}

/// Paint the body for device tier `tier`.
pub fn design(tier: u8) -> Design {
    let (w, h) = (LEN, H);
    // What each cell is: 0 air, 1 armour, 2 plate seam (dark), 3 rib
    // (bone), 4 gap (glow), 5 sinew (underside), 6 dark (maw, socket), 7
    // light (rib tops, brow), 8 horn.
    let mut g = vec![0u8; w * h];
    let set = |g: &mut Vec<u8>, x: i32, y: i32, b: u8| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            g[(h - 1 - y as usize) * w + x as usize] = b;
        }
    };
    let get = |g: &Vec<u8>, x: i32, y: i32| -> u8 {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h { g[(h - 1 - y as usize) * w + x as usize] } else { 0 }
    };
    // The shell: a long low dome from x 8 to 182, its belly at y 0..5.
    let (sx0, sx1) = (8.0f32, 182.0f32);
    let top = |x: f32| -> f32 {
        let u = ((x - (sx0 + sx1) / 2.0) / ((sx1 - sx0) / 2.0)).clamp(-1.0, 1.0);
        6.0 + 48.0 * (1.0 - u * u).max(0.0).powf(0.55)
    };
    for x in sx0 as i32..=sx1 as i32 {
        let t = top(x as f32) as i32;
        for y in 0..=t {
            set(&mut g, x, y, if y < 5 { 5 } else { 1 });
        }
    }
    // The head: low and heavy at the front, a maw under a brow.
    for x in 176..198 {
        let hh = 24 - ((x - 176) as f32 * 0.45) as i32;
        for y in 2..hh {
            set(&mut g, x, y, 1);
        }
    }
    for x in 190..198 {
        for y in 4..11 {
            set(&mut g, x, y, 6);
        }
    }
    for x in 184..197 {
        set(&mut g, x, 13, 7);
    }
    let eyes = [(188, 15), (193, 14)];
    // Plate seams: rows and staggered joints.
    for x in sx0 as i32..=sx1 as i32 {
        let t = top(x as f32) as i32;
        for &yy in &[16, 28, 40] {
            if yy < t - 2 && get(&g, x, yy) == 1 {
                set(&mut g, x, yy, 2);
            }
        }
        let band = (0..4).find(|&k| [5, 16, 28, 40, 99][k] <= t && t < [16, 28, 40, 99, 99][k]).unwrap_or(0);
        let _ = band;
        for (k, &(y0, y1)) in [(6, 15), (17, 27), (29, 39), (41, 60)].iter().enumerate() {
            if (x + k as i32 * 7) % 18 == 0 {
                for y in y0..=y1.min(t - 1) {
                    if get(&g, x, y) == 1 {
                        set(&mut g, x, y, 2);
                    }
                }
            }
        }
    }
    // Ribs: pale, a block proud, from the belly up three quarters of the
    // way; between each pair a gap where the furnace shows.
    let mut gaps = Vec::new();
    let mut rx = 24;
    while rx < 168 {
        let t = top(rx as f32) as i32;
        for y in 5..(t * 3 / 4) {
            set(&mut g, rx, y, 3);
            set(&mut g, rx + 1, y, 3);
        }
        set(&mut g, rx, t * 3 / 4, 7);
        set(&mut g, rx + 1, t * 3 / 4, 7);
        let gx = rx + 7;
        let gt = (top(gx as f32) as i32 * 9 / 16).max(8);
        for y in 6..gt {
            for x in gx..gx + 2 {
                set(&mut g, x, y, 4);
                gaps.push((x, y));
            }
        }
        rx += 15;
    }
    // Horn stacks: curving back from the rear of the back, banded.
    let mut stacks = Vec::new();
    for (k, &bx) in [40.0f32, 54.0, 68.0].iter().enumerate() {
        let base = top(bx) - 2.0;
        let tall = 30.0 + 8.0 * k as f32;
        let n = tall as i32;
        let mut tip = (bx, base);
        for i in 0..n {
            let f = i as f32 / n as f32;
            let cx = bx - 9.0 * f * f;
            let cy = base + i as f32;
            let r = (3.0 - 1.6 * f).max(1.0);
            for dx in -(r as i32)..=(r as i32) {
                let b = if (i / 4) % 2 == 0 { 8 } else { 3 };
                set(&mut g, (cx + dx as f32) as i32, cy as i32, b);
            }
            tip = (cx, cy);
        }
        set(&mut g, tip.0 as i32, tip.1 as i32, 6);
        stacks.push((tip.0, tip.1 + 1.0));
    }
    // The heart socket: a window in the carapace mid-back, closed at tier 0
    // (the art critic: devices not yet fitted show as closed sockets).
    let hx = 112;
    let ht = top(hx as f32) as i32;
    let heart = (hx, ht - 15, hx + 12, ht - 5);
    for x in heart.0..=heart.2 {
        for y in heart.1..=heart.3 {
            let edge = x == heart.0 || x == heart.2 || y == heart.1 || y == heart.3;
            set(&mut g, x, y, if edge { 7 } else if tier == 0 { 2 } else { 6 });
        }
    }
    let hatch = (128.0, top(128.0) + 1.0);
    // Paint: the machine palette, lit from above (a block with air over it
    // a step lighter, one with air under it a step darker).
    let mut px = vec![0u8; w * h * 4];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let b = get(&g, x, y);
            if b == 0 {
                continue;
            }
            let gr = grain(x as usize, y as usize);
            let up = get(&g, x, y + 1) == 0;
            let down = get(&g, x, y - 1) == 0;
            let step = if up { 1 } else if down || y < 3 { -1 } else { 0 };
            let c = match b {
                1 => Metal::Armour.lit(gr, step),
                2 => Metal::Dark.rgb(gr),
                3 => Metal::Bone.lit(gr, step),
                4 => Metal::Dark.rgb(gr * 0.5),
                5 => Metal::Sinew.lit(gr, -1),
                6 => Metal::Dark.rgb(0.0),
                7 => Metal::Light.lit(gr, 0),
                _ => Metal::Bone.lit(gr, step.min(0)),
            };
            let i = ((h as i32 - 1 - y) as usize * w + x as usize) * 4;
            px[i] = (c[0] * 255.0).clamp(0.0, 255.0) as u8;
            px[i + 1] = (c[1] * 255.0).clamp(0.0, 255.0) as u8;
            px[i + 2] = (c[2] * 255.0).clamp(0.0, 255.0) as u8;
            px[i + 3] = 255;
        }
    }
    let to_m = |x: f32, y: f32| (x + 0.5 - w as f32 / 2.0, y + 0.5 - h as f32 / 2.0);
    Design {
        px,
        gaps: gaps.into_iter().map(|(x, y)| (x - w as i32 / 2, y - h as i32 / 2)).collect(),
        stacks: stacks.into_iter().map(|(x, y)| to_m(x, y)).collect(),
        hips: [to_m(30.0, 3.0), to_m(70.0, 3.0), to_m(122.0, 3.0), to_m(162.0, 3.0)],
        maw: to_m(197.0, 7.0),
        hatch: to_m(hatch.0, hatch.1),
        heart: (heart.0 - w as i32 / 2, heart.1 - h as i32 / 2, heart.2 - w as i32 / 2, heart.3 - h as i32 / 2),
        eyes: [(eyes[0].0 - w as i32 / 2, eyes[0].1 - h as i32 / 2), (eyes[1].0 - w as i32 / 2, eyes[1].1 - h as i32 / 2)],
    }
}

/// The painted bodies, by tier (painted once each).
static DESIGNS: std::sync::LazyLock<std::sync::Mutex<HashMap<u8, std::sync::Arc<Design>>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

pub fn design_for(tier: u8) -> std::sync::Arc<Design> {
    DESIGNS.lock().unwrap().entry(tier).or_insert_with(|| std::sync::Arc::new(design(tier))).clone()
}

/// Where it is at game time `now`: its middle (world m), the angle of its
/// length (radians, the way its head points when facing +1), which way it
/// faces, its feet (world m), and the swinging foot's lift (m).
pub struct Pose {
    pub mid: (f64, f64),
    pub angle: f64,
    pub facing: f32,
    pub feet: [(f64, f64); 4],
    pub folded: f32,
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn pose(a: &dft_sim::swarm::AccView, now: f64) -> Pose {
    let at = |ang: f64, r: f64| (ang.cos() * r, ang.sin() * r);
    let mut fa = a.foot_a;
    let mut fr = a.foot_r;
    let mut lift = [0.0f64; 4];
    let mut body_a = a.a;
    if let Some((leg, from, to, to_r, b0, b1, t0, t1)) = a.stride {
        let p = ((now - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
        // (Lifted slowly, set down fast: the cinematic critic.)
        let q = p.powf(1.8);
        let l = leg as usize;
        fa[l] = from + (to - from) * q;
        fr[l] = a.foot_r[l] + (to_r - a.foot_r[l]) * q;
        lift[l] = 5.0 * (std::f64::consts::PI * p.powf(0.7)).sin().max(0.0);
        body_a = b0 + (b1 - b0) * smooth(p);
    }
    let feet: [(f64, f64); 4] = std::array::from_fn(|i| {
        let (x, y) = at(fa[i], fr[i] + lift[i]);
        (x, y)
    });
    // The body: over its feet, eased to the slope from rear pair to front
    // pair.
    let rear = ((feet[0].0 + feet[1].0) / 2.0, (feet[0].1 + feet[1].1) / 2.0);
    let front = ((feet[2].0 + feet[3].0) / 2.0, (feet[2].1 + feet[3].1) / 2.0);
    // (Its length pointed clockwise round the body, so its picture's up is
    // away from the body's centre; the head then at +x faces clockwise, so a
    // walker facing counter-clockwise is drawn flipped.)
    let angle = (rear.1 - front.1).atan2(rear.0 - front.0);
    let ground = fr.iter().sum::<f64>() / 4.0;
    let mut r = ground + BELLY_M + H as f64 / 2.0 - 3.0;
    let mut folded = 0.0f32;
    if now < a.landed {
        // Lowered from the mother swarm, folded, at landfall.
        let t = ((now - a.dropped) / (a.landed - a.dropped).max(1e-3)).clamp(0.0, 1.0);
        let high = a.mother_r - 20.0;
        r = high + (r - high) * smooth(t);
        folded = (1.0 - ((t - 0.75) / 0.25).clamp(0.0, 1.0)) as f32;
    }
    Pose { mid: at(body_a, r), angle, facing: -a.facing, feet, folded }
}

#[derive(Resource, Default)]
pub struct AccSprites {
    shown: HashMap<u32, (Entity, u8, Handle<Image>)>,
}

#[derive(Component)]
struct AccBody;

/// Its body's sprite, placed each frame.
fn place(mut commands: Commands, mut sp: ResMut<AccSprites>, mut images: ResMut<Assets<Image>>, run: Option<Res<crate::Run>>, view: Res<crate::view::View>, fleet: Res<crate::drones::Fleet>, mut q: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<AccBody>>) {
    let Some(run) = run else { return };
    let (accs, now) = {
        let out = run.0.out.lock();
        (out.stats.accs.clone(), fleet.clock)
    };
    let v = &*view;
    for a in &accs {
        let entry = sp.shown.get(&a.id).cloned();
        let (e, tier) = match entry {
            Some((e, t, _)) if t == a.tier => (e, t),
            other => {
                if let Some((e, _, h)) = other {
                    commands.entity(e).despawn();
                    images.remove(&h);
                }
                let d = design_for(a.tier);
                let img = crate::storage::picture_pub(LEN, H, d.px.clone());
                let h = images.add(img);
                let e = commands.spawn((Sprite { image: h.clone(), custom_size: Some(Vec2::ONE), ..default() }, Transform::from_xyz(0.0, 0.0, Z_BODY), Visibility::Hidden, AccBody)).id();
                sp.shown.insert(a.id, (e, a.tier, h));
                (e, a.tier)
            }
        };
        let _ = tier;
        let Ok((mut tf, mut sprite, mut vis)) = q.get_mut(e) else { continue };
        let p = pose(a, now);
        let s = v.to_screen(p.mid.0, p.mid.1);
        let size = Vec2::new((LEN as f64 / v.mpp) as f32, (H as f64 / v.mpp) as f32);
        let on = s.x > -size.x && s.x < v.w as f32 + size.x && s.y > -size.x && s.y < v.h as f32 + size.x;
        let _ = on;
        *vis = Visibility::Visible;
        tf.translation = Vec3::new(s.x, s.y, Z_BODY);
        tf.rotation = Quat::from_rotation_z(p.angle as f32);
        sprite.custom_size = Some(size);
        sprite.flip_x = p.facing < 0.0;
    }
}

/// Whether stack `k` of accumulator `id` puffs this frame (six a second).
fn puff_due(id: u32, k: usize, real_t: f64) -> bool {
    static LAST: std::sync::LazyLock<std::sync::Mutex<HashMap<(u32, usize), f64>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    let mut m = LAST.lock().unwrap();
    let last = m.entry((id, k)).or_insert(0.0);
    if real_t - *last >= 1.0 / 6.0 || real_t < *last {
        *last = real_t;
        true
    } else {
        false
    }
}

/// Its sprite's depth: behind the drones' blocks (its legs, glow and
/// couriers are drawn over it), in front of the ground.
pub const Z_BODY: f32 = 9.2;

/// Draw its legs, glow, stacks' fire and couriers into the drones' blocks;
/// its lights into `lights` (world x, y, reach, colour, intensity). Returns
/// the blocks drawn.
#[allow(clippy::too_many_arguments)]
pub fn draw(scr: &Screen, v: &crate::view::View, a: &dft_sim::swarm::AccView, now: f64, real_t: f64, lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, lights: &mut Vec<(f64, f64, f64, [f32; 3], f32)>) -> usize {
    let p = pose(a, now);
    let d = design_for(a.tier);
    let f = p.facing;
    let (ca, sa) = (p.angle.cos(), p.angle.sin());
    let to_world = |lx: f32, ly: f32| -> (f64, f64) {
        let lx = (lx * f) as f64;
        (p.mid.0 + lx * ca - ly as f64 * sa, p.mid.1 + lx * sa + ly as f64 * ca)
    };
    let mut quads = 0;
    // The legs: plated limbs from the hips to the feet, a bone knuckle at
    // each knee, the far pair (1 and 3) a step darker.
    let mut ras = Raster::new(scr, v.to_screen(p.mid.0, p.mid.1), 0.0);
    let rel = |w: (f64, f64)| ((w.0 - p.mid.0) as f32, (w.1 - p.mid.1) as f32);
    for leg in [1usize, 3, 0, 2] {
        let far = leg % 2 == 1;
        // (Feet go counter-clockwise; the picture's +x is clockwise.)
        let hip_l = d.hips[if f > 0.0 { 3 - leg } else { leg }];
        let hip = to_world(hip_l.0, hip_l.1);
        let foot = if p.folded > 0.0 {
            let fold = to_world(hip_l.0, hip_l.1 - 6.0);
            let w = p.folded as f64;
            (p.feet[leg].0 * (1.0 - w) + fold.0 * w, p.feet[leg].1 * (1.0 - w) + fold.1 * w)
        } else {
            p.feet[leg]
        };
        let (hx, hy) = rel(hip);
        let (fx, fy) = rel(foot);
        let (dx, dy) = (fx - hx, fy - hy);
        let dist = dx.hypot(dy).max(1e-3);
        let reach = THIGH_M + SHIN_M;
        let along = (dist / 2.0).min(reach / 2.0);
        let bend = (THIGH_M * THIGH_M - along * along).max(0.0).sqrt();
        // (Knees forward on the front legs, back on the hind, as a heavy
        // walker's.)
        let front = if f > 0.0 { leg <= 1 } else { leg >= 2 };
        let side = if front { f } else { -f } * if (dx * sa as f32 - dy * ca as f32) > 0.0 { 1.0 } else { -1.0 };
        let (nx, ny) = (-dy / dist * side, dx / dist * side);
        let knee = (hx + dx / 2.0 + nx * bend, hy + dy / 2.0 + ny * bend);
        let shade = if far { -1 } else { 0 };
        let seg = |ras: &mut Raster, a0: (f32, f32), a1: (f32, f32), w0: f32, w1: f32, m: Metal| {
            let len = (a1.0 - a0.0).hypot(a1.1 - a0.1).max(1e-3);
            let n = len.ceil() as i32;
            let (px, py) = (-(a1.1 - a0.1) / len, (a1.0 - a0.0) / len);
            for i in 0..=n {
                let t = i as f32 / n as f32;
                let (cx, cy) = (a0.0 + (a1.0 - a0.0) * t, a0.1 + (a1.1 - a0.1) * t);
                let wdt = w0 + (w1 - w0) * t;
                let k = (wdt / 2.0).ceil() as i32;
                for j in -k..=k {
                    let o = j as f32 * (wdt / (2.0 * k.max(1) as f32));
                    let gr = crate::rnd::unit((leg as u64) << 16 ^ (i as u64) << 4 ^ (j + 8) as u64, 0x1E6) as f32;
                    let edge = j == -k || j == k;
                    ras.put((cx + px * o).floor(), (cy + py * o).floor(), lin(m.lit(gr, if edge { shade - 1 } else { shade })));
                }
            }
        };
        seg(&mut ras, (hx, hy), knee, 7.0, 4.5, Metal::Armour);
        seg(&mut ras, knee, (fx, fy), 4.5, 3.0, Metal::Armour);
        for j in -1..=1 {
            for k in -1..=1 {
                ras.put((knee.0 + j as f32).floor(), (knee.1 + k as f32).floor(), lin(Metal::Bone.lit(0.5, shade)));
            }
        }
        for j in -2..=2 {
            ras.put((fx + j as f32).floor(), fy.floor(), lin(Metal::Dark.rgb(0.3)));
        }
    }
    quads += ras.flush(pos, col);
    // The glow through its ribs (its buffer, rising), the stacks' fire, its
    // eyes, and the heart once grown: all in its own frame.
    let mut ras = Raster::new(scr, v.to_screen(p.mid.0, p.mid.1), p.angle as f32);
    let fill = a.charge.max(if a.burning { 0.15 } else { 0.0 });
    let flick = |x: i32, y: i32| (real_t * 3.0 + crate::rnd::unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, 0xF1) as f64 * 6.28).sin() as f32;
    let (y_lo, y_hi) = d.gaps.iter().fold((i32::MAX, i32::MIN), |m, g| (m.0.min(g.1), m.1.max(g.1)));
    let span = (y_hi - y_lo).max(1) as f32;
    for &(gx, gy) in &d.gaps {
        let h = (gy - y_lo) as f32 / span;
        let lvl = fill + 0.06 * flick(gx, gy);
        if h > lvl {
            continue;
        }
        // (Hottest low down: the furnace's fire steps, never white held.)
        let q = (0.3 + 0.6 * (h / lvl.max(0.05))) as f64;
        let c = match a.tier {
            0 | 2 => crate::look::FIRE.at(q.max(if a.tier == 2 { 0.15 } else { 0.25 })),
            1 => crate::look::FIRE.at(0.45 + q * 0.2),
            3 => crate::look::PLASMA.at(q),
            _ => Metal::Dark.rgb(0.0),
        };
        ras.put(gx as f32 * f - if f < 0.0 { 1.0 } else { 0.0 }, gy as f32, lin(c));
    }
    // The stacks: fire licking at their mouths while it burns.
    if a.burning {
        for (k, &(sx, sy)) in d.stacks.iter().enumerate() {
            let n = 2 + ((real_t * 5.0 + k as f64 * 1.7).sin() > 0.3) as i32;
            for i in 0..n {
                let c = crate::look::FIRE.at(0.3 + 0.18 * i as f64);
                ras.put((sx * f).floor(), (sy + i as f32).floor(), lin(c));
            }
            let (wx, wy) = to_world(sx, sy + 1.0);
            lights.push((wx, wy, 30.0, [255.0, 150.0, 60.0], 0.7));
            // Its smoke, six puffs a second a stack, only on screen.
            let sp = v.to_screen(wx, wy);
            let on = sp.x.abs() < v.w as f32 * 0.6 + 200.0 && sp.y.abs() < v.h as f32 * 0.6 + 200.0;
            if on && puff_due(a.id, k, real_t) {
                crate::smoke::stack(wx, wy, now, 1.0, -(f as f64) * 1.5);
            }
        }
    }
    // The heart, once grown past the furnace: its light through its window
    // (fission a dull red-orange heat; fusion fire no brighter than step 1,
    // pulsing; antimatter plasma flashes; a black hole a dark cavity with a
    // steady edge-on band: the art critic's palettes, never a ring).
    if a.tier > 0 {
        let (x0, y0, x1, y1) = d.heart;
        for x in x0 + 1..x1 {
            for y in y0 + 1..y1 {
                let c = match a.tier {
                    1 => crate::look::FIRE.at(0.6),
                    2 => crate::look::FIRE.at(if (real_t * 1.3).sin() > 0.6 { 0.15 } else { 0.3 }),
                    3 => crate::look::PLASMA.at(if crate::rnd::unit((real_t * 6.0) as u64, (x * 31 + y) as u64) > 0.85 { 0.15 } else { 0.5 }),
                    _ => {
                        if (y - (y0 + y1) / 2).abs() <= 1 {
                            crate::look::FIRE.at(0.35)
                        } else {
                            Metal::Dark.rgb(0.0)
                        }
                    }
                };
                ras.put(x as f32 * f - if f < 0.0 { 1.0 } else { 0.0 }, y as f32, lin(c));
            }
        }
    }
    for &(ex, ey) in &d.eyes {
        ras.put(ex as f32 * f - if f < 0.0 { 1.0 } else { 0.0 }, ey as f32, lin([lc[0] * lamp, lc[1] * lamp, lc[2] * lamp]));
    }
    quads += ras.flush(pos, col);
    // Its glow on the ground under it, the way it reads from orbit (the art
    // critic: glow pooled on the ground, not a marker).
    if fill > 0.05 {
        let (gx, gy) = to_world(0.0, -(H as f32) / 2.0);
        lights.push((gx, gy, 140.0, [255.0, 140.0, 60.0], 0.5 + 0.5 * fill));
    }
    // Couriers: fuel down to its maw, cells up from its back, a strand of
    // five each, winding.
    let maw = to_world(d.maw.0, d.maw.1);
    let hatch = to_world(d.hatch.0, d.hatch.1);
    let up_dir = (p.mid.0 / p.mid.0.hypot(p.mid.1).max(1.0), p.mid.1 / p.mid.0.hypot(p.mid.1).max(1.0));
    let mut n = 0;
    for (k, &(up, t0, t1, _el)) in a.trips.iter().enumerate() {
        if n > 120 {
            break;
        }
        let low = if up { hatch } else { maw };
        let mid_r = a.mother_r;
        let high = (up_dir.0 * mid_r, up_dir.1 * mid_r);
        for i in 0..5 {
            let lag = i as f64 * 0.06;
            let mut s = ((now - t0) / (t1 - t0).max(1e-3) - lag).clamp(0.0, 1.0);
            if s <= 0.0 || s >= 1.0 {
                continue;
            }
            if !up {
                s = 1.0 - s;
            }
            let e = smooth(s);
            let (x, y) = (low.0 + (high.0 - low.0) * e, low.1 + (high.1 - low.1) * e);
            let wind = (s * std::f64::consts::PI).sin() * 18.0 * ((now * 0.8 + k as f64 * 1.3 + i as f64 * 0.4).sin());
            let (wx, wy) = (x - up_dir.1 * wind, y + up_dir.0 * wind);
            let sp = v.to_screen(wx, wy);
            let dir = if up { (up_dir.0 as f32, up_dir.1 as f32) } else { (-up_dir.0 as f32, -up_dir.1 as f32) };
            crate::machines::draw_courier(scr, sp, (k * 5 + i) as u32 ^ 0xACC, dir, lc, lamp, pos, col);
            // Its load: a dark block of fuel, or a glowing cell.
            let mut r2 = Raster::new(scr, sp, 0.0);
            let c = if up { lin([lc[0] * 1.3, lc[1] * 1.3, lc[2] * 1.3]) } else { lin(Metal::Dark.rgb(0.6)) };
            r2.put(-0.5, -1.5, c);
            quads += r2.flush(pos, col);
            n += 1;
        }
    }
    quads
}
