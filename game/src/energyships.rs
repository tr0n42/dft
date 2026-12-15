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

use crate::energy_art::{paint_ship as paint, ship_lamps as lamp_pic, Painted, SH as H, SW as W};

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
