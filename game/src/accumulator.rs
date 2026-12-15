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

use bevy::prelude::*;
use std::collections::HashMap;

pub struct AccumulatorPlugin;

impl Plugin for AccumulatorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AccSprites>().add_systems(Update, place);
    }
}

pub use crate::energy_art::{design_for, pose, LEN};
use crate::energy_art::H;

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

/// Draw an accumulator's moving parts into the drones' blocks, and pour its
/// stacks' smoke while they are in view.
#[allow(clippy::too_many_arguments)]
pub fn draw(scr: &crate::machines::Screen, v: &crate::view::View, a: &dft_sim::swarm::AccView, now: f64, real_t: f64, lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, lights: &mut Vec<(f64, f64, f64, [f32; 3], f32)>) -> usize {
    let mut puffs = Vec::new();
    let q = crate::energy_art::draw(scr, &|x, y| v.to_screen(x, y), a, now, real_t, lc, lamp, pos, col, lights, &mut puffs);
    for (k, (wx, wy, side)) in puffs.into_iter().enumerate() {
        let sp = v.to_screen(wx, wy);
        let on = sp.x.abs() < v.w as f32 * 0.6 + 200.0 && sp.y.abs() < v.h as f32 * 0.6 + 200.0;
        if on && puff_due(a.id, k, real_t) {
            crate::smoke::stack(wx, wy, now, 1.0, side);
        }
    }
    q
}
