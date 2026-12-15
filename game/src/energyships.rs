//! The energy storage ships (the simulation's `energy_ships`): the swarm's
//! reserve of energy, the cells the Accumulator's couriers bring up (Benjamin,
//! 15 Dec: "Implement Energy Storage ships much like mass storage ships ...
//! the accumulator's spare energy is containerized in some form and hauled
//! back to the swarm for storage in energy storage ships").
//!
//! Painted as the mass storage ships are (per-block grain, a shadowed lower
//! edge), in the machine palette only, with a biomechanical hull: a rounded
//! carapace over pale ribs, a prow with an eye, and a bank of cells behind a
//! cage (the art critic, 15 Dec). The cells light from the bottom up with the
//! ship's own share of the reserve, ship by ship: the first full before the
//! next has any (never one fill for all: the art and cinematic critics). A
//! new ship is set block by block. They ride in the mother swarm's lower
//! half, near its middle.

use bevy::prelude::*;

pub struct EnergyShipsPlugin;

impl Plugin for EnergyShipsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Ships>().add_systems(Update, place);
    }
}

const W: usize = 64;
const H: usize = 22;

struct Ship {
    hull: Entity,
    lamps: Entity,
    image: Handle<Image>,
    lamp_image: Handle<Image>,
    lit: usize,
    built: usize,
    p: Painted,
}

#[derive(Resource, Default)]
struct Ships {
    ships: Vec<Ship>,
    centre: f64,
}

#[derive(Component)]
struct EnergyShip;

/// The painted ship: its picture, its cells in the order they light (bottom
/// row first), and the order its blocks are set in when it is built.
struct Painted {
    px: Vec<u8>,
    cells: Vec<Vec<usize>>,
    order: Vec<usize>,
}

fn paint(seed: u64) -> Painted {
    use crate::machines::Metal;
    let mut kind = vec![0u8; W * H];
    let idx = |x: usize, y: usize| (H - 1 - y) * W + x;
    let top = |x: f32| -> f32 {
        let u = ((x - 31.0) / 29.0).clamp(-1.0, 1.0);
        3.0 + 15.0 * (1.0 - u * u).max(0.0).powf(0.5)
    };
    for x in 2..61 {
        let t = top(x as f32) as usize;
        for y in 1..=t.min(H - 1) {
            kind[idx(x, y)] = if y <= 2 { 5 } else { 1 };
        }
    }
    // The prow: tapering forward, an eye in the swarm's light.
    for x in 58..63 {
        for y in 3..(10 - (x - 58)) {
            kind[idx(x, y)] = 1;
        }
    }
    // Ribs, pale, every eight blocks.
    for x in (6..58).step_by(8) {
        let t = top(x as f32) as usize;
        for y in 3..t.min(H - 1) {
            kind[idx(x, y)] = 3;
        }
    }
    // The bank: 2x2 cells in a dark cage, rows of them.
    let mut cells: Vec<Vec<usize>> = Vec::new();
    for (row, y0) in [4usize, 7, 10, 13].iter().enumerate() {
        for x0 in (8..56).step_by(3) {
            let ok = (0..2).all(|dy| (0..2).all(|dx| top((x0 + dx) as f32) as usize > y0 + dy + 1));
            if !ok || (x0 - 6) % 8 == 0 || (x0 - 5) % 8 == 0 {
                continue;
            }
            let mut c = Vec::new();
            for dy in 0..2 {
                for dx in 0..2 {
                    kind[idx(x0 + dx, y0 + dy)] = 4;
                    c.push(idx(x0 + dx, y0 + dy));
                }
            }
            let _ = row;
            cells.push(c);
        }
    }
    kind[idx(60, 6)] = 6;
    let mut px = vec![0u8; W * H * 4];
    for y in 0..H {
        for x in 0..W {
            let i = idx(x, y);
            let b = kind[i];
            if b == 0 {
                continue;
            }
            let g = crate::rnd::unit(seed ^ (i as u64) << 8, 0xE5) as f32;
            let air_up = y + 1 >= H || kind[idx(x, y + 1)] == 0;
            let air_down = y == 0 || kind[idx(x, y - 1)] == 0;
            let step = if air_up { 1 } else if air_down { -1 } else { 0 };
            let c = match b {
                1 => Metal::Armour.lit(g, step),
                3 => Metal::Bone.lit(g, step),
                4 => Metal::Dark.rgb(0.2),
                5 => Metal::Sinew.lit(g, -1),
                _ => Metal::Light.rgb(0.8),
            };
            px[i * 4] = (c[0] * 255.0) as u8;
            px[i * 4 + 1] = (c[1] * 255.0) as u8;
            px[i * 4 + 2] = (c[2] * 255.0) as u8;
            px[i * 4 + 3] = 255;
        }
    }
    let mut order: Vec<(f64, usize)> = (0..W * H).filter(|&i| px[i * 4 + 3] > 0).map(|i| (crate::rnd::unit(seed, i as u64 + 7), i)).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    Painted { px, cells, order: order.into_iter().map(|e| e.1).collect() }
}

fn lamp_pic(p: &Painted, lit: usize) -> Vec<u8> {
    let mut px = vec![0u8; W * H * 4];
    for c in p.cells.iter().take(lit) {
        for &i in c {
            px[i * 4..i * 4 + 4].copy_from_slice(&[255, 255, 255, 255]);
        }
    }
    px
}

#[allow(clippy::too_many_arguments)]
fn place(mut commands: Commands, mut st: ResMut<Ships>, mut images: ResMut<Assets<Image>>, run: Option<Res<crate::Run>>, view: Res<crate::view::View>, swarm: Res<crate::swarmview::SwarmNow>, lights: Res<crate::lights::Lights>, fleet: Res<crate::drones::Fleet>, time: Res<Time<Real>>, mut q: Query<(&mut Transform, &mut Sprite, &mut Visibility), With<EnergyShip>>) {
    let Some(run) = run else { return };
    let sh = swarm.0;
    let (n, built, reserve, ship_e) = {
        let out = run.0.out.lock();
        (out.stats.energy_ships as usize, out.stats.ships_built.clone(), out.stats.energy, out.stats.ship_e)
    };
    let now = fleet.clock;
    // A new body: start over.
    if (st.centre - sh.centre).abs() > 1e-9 || !sh.exists() {
        for s in std::mem::take(&mut st.ships) {
            commands.entity(s.hull).despawn();
            commands.entity(s.lamps).despawn();
            images.remove(&s.image);
            images.remove(&s.lamp_image);
        }
        st.centre = sh.centre;
    }
    if !sh.exists() {
        return;
    }
    while st.ships.len() < n.min(64) {
        let k = st.ships.len();
        let p = paint(dft_sim::noise::hash(k as u64, 3, 0, 0xE5E5));
        // (Those it arrived with are there whole; a new one is set block by
        // block over its first dozen seconds.)
        let born = built.get(k.saturating_sub(n - built.len())).copied();
        let first = born.is_none() || k < n - built.len();
        let image = images.add(crate::storage::picture_pub(W, H, if first { p.px.clone() } else { vec![0u8; W * H * 4] }));
        let lamp_image = images.add(crate::storage::picture_pub(W, H, lamp_pic(&p, 0)));
        let hull = commands.spawn((Sprite { image: image.clone(), custom_size: Some(Vec2::ONE), ..default() }, Transform::from_xyz(0.0, 0.0, crate::swarmview::Z_INSIDE + 0.02), Visibility::Hidden, EnergyShip)).id();
        let lamps = commands.spawn((Sprite { image: lamp_image.clone(), custom_size: Some(Vec2::ONE), color: lights.color(), ..default() }, Transform::from_xyz(0.0, 0.0, crate::swarmview::Z_INSIDE + 0.021), Visibility::Hidden, EnergyShip)).id();
        st.ships.push(Ship { hull, lamps, image, lamp_image, lit: 0, built: if first { usize::MAX } else { 0 }, p });
    }
    let real = time.elapsed_secs_f64();
    let v = &*view;
    let total = st.ships.len();
    for (k, s) in st.ships.iter_mut().enumerate() {
        let p = &s.p;
        // Being built: its blocks set in their order.
        if s.built != usize::MAX {
            let born = built.get(k.saturating_sub(n - built.len())).copied().unwrap_or(now);
            let f = ((now - born) / 12.0).clamp(0.0, 1.0);
            let want = (f * p.order.len() as f64) as usize;
            if want != s.built {
                s.built = want;
                let mut px = vec![0u8; W * H * 4];
                for &i in p.order.iter().take(want) {
                    px[i * 4..i * 4 + 4].copy_from_slice(&p.px[i * 4..i * 4 + 4]);
                }
                if let Some(mut img) = images.get_mut(&s.image) {
                    img.data = Some(px);
                }
                if f >= 1.0 {
                    s.built = usize::MAX;
                }
            }
        }
        // Its share of the reserve, lighting its cells from the bottom.
        let fill = ((reserve - k as f64 * ship_e) / ship_e.max(1.0)).clamp(0.0, 1.0);
        let lit = (fill * p.cells.len() as f64).round() as usize;
        if lit != s.lit && s.built == usize::MAX {
            s.lit = lit;
            if let Some(mut img) = images.get_mut(&s.lamp_image) {
                img.data = Some(lamp_pic(p, lit));
            }
        }
        // Where: in a row near the mother swarm's middle, in its lower half,
        // easing up and down a little.
        let spacing = 80.0 / sh.alt.max(1.0);
        let a = sh.centre + (k as f64 - (total as f64 - 1.0) / 2.0) * spacing;
        let (mid, half) = sh.at(a);
        let rr = mid - half * 0.45 + (real * 0.11 + k as f64 * 1.7).sin() * 1.5;
        let (x, y) = (a.cos() * rr, a.sin() * rr);
        let sp = v.to_screen(x, y);
        let size = Vec2::new((W as f64 / v.mpp) as f32, (H as f64 / v.mpp) as f32);
        let rot = Quat::from_rotation_z((a - std::f64::consts::FRAC_PI_2) as f32);
        for (e, z) in [(s.hull, 0.02), (s.lamps, 0.021)] {
            let Ok((mut tf, mut sprite, mut vis)) = q.get_mut(e) else { continue };
            *vis = Visibility::Visible;
            tf.translation = Vec3::new(sp.x.round(), sp.y.round(), crate::swarmview::Z_INSIDE + z);
            tf.rotation = rot;
            sprite.custom_size = Some(size);
            if z > 0.0205 {
                let c = lights.color();
                if sprite.color != c {
                    sprite.color = c;
                }
            }
        }
    }
}
