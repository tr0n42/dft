//! The swarm seen from far off, where single cutters can't be told apart
//! (Benjamin, 14 Dec 2026: "How would you choose to represent these flocks in
//! far zoom or full planet zoom? I want something fancier than icons ... do
//! your more complex one but also integrate an icon system as well that jives
//! with the current art standard. We'll let the player switch between an
//! 'info' view and a 'pretty' view later. default to the pretty view").
//!
//! Both views are drawn from the swarm's numbers alone (each flock's and each
//! far sector's place and count, the haulers in flight), nothing per cutter:
//!
//! **Pretty** (the default): the swarm as a living crust with lights.
//! - A crust of swarm metal on the ground a flock or a far sector works, in
//!   the world's own blocks: as thick as the cutters there make it, its
//!   texture crawling along the ground, eyes glimmering in it.
//! - Each flock's glow in the swarm's colour, through the lighting: brighter
//!   the more cutters, each glimmering at its own pace, like cities from
//!   orbit.
//! - Threads: each hauler in flight is a bright bead on a dotted thread
//!   between its flock and the mother swarm, the dots running its way.
//!
//! **Info** (Tab switches; `far_info` in the tuning forces it): block-built
//! marks in the machine palette: mandibles for a flock with a bar of how full
//! it is, a wider mark for a far sector, a hull for a hauler with its load.
//!
//! Either fades in between FADE_FROM and FADE_TO metres a pixel, as the
//! cutters' own marks thin out.

use crate::look::Metal;
use crate::view::View;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use dft_sim::swarm::HaulerState;
use std::f64::consts::TAU;

pub struct FarViewPlugin;

impl Plugin for FarViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Mode>().add_systems(Startup, setup).add_systems(Update, (toggle.run_if(not(bevy_egui::input::egui_wants_any_keyboard_input)), draw));
    }
}

/// Which far view is shown.
#[derive(Resource, Default)]
pub struct Mode {
    pub info: bool,
}

#[derive(Resource)]
struct Layer(Handle<Mesh>);

/// The far view fades in from this many metres a pixel to that.
const FADE_FROM: f64 = 2.5;
const FADE_TO: f64 = 5.0;
/// How far a flock works along the ground either side of its landing point
/// (m), and the stretch a far sector eats.
const FLOCK_REACH_M: f64 = 170.0;
const SECTOR_M: f64 = 1100.0;
/// A cutter's area as crust (m2), and the most rows of blocks a crust is.
const CUTTER_M2: f64 = 1.4;
const ROWS_MOST: i64 = 4;
/// The crust's texture crawls along the ground at this pace (m/s).
const CRAWL_MPS: f64 = 5.0;
/// One block in this many of the crust is an eye.
const EYE_ONE_IN: u64 = 6;
/// A mark's blocks are this many pixels (info view), and marks are kept
/// this far apart on the screen (the one with more cutters wins the place).
const MARK_BLOCK_PX: f32 = 3.0;
const MARK_APART_PX: f32 = 26.0;
/// A thread's dots, and how long a bead's tail is (s of its flight).
const THREAD_DOTS: usize = 16;
const BEAD_TAIL_S: f64 = 1.2;

fn setup(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<ColorMaterial>>) {
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; 3]);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; 3]);
    let h = meshes.add(m);
    // (Over the ground and the cutters' marks, under blasts.)
    commands.spawn((Mesh2d(h.clone()), MeshMaterial2d(materials.add(ColorMaterial::default())), Transform::from_xyz(0.0, 0.0, 10.8), NoFrustumCulling));
    commands.insert_resource(Layer(h));
}

fn toggle(keys: Res<ButtonInput<KeyCode>>, mut mode: ResMut<Mode>) {
    if keys.just_pressed(KeyCode::Tab) {
        mode.info = !mode.info;
    }
}

fn smooth(x: f64) -> f64 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn unit(h: u64, k: i64) -> f64 {
    dft_sim::noise::unit(dft_sim::noise::hash(h, k, 0, 0xFA12))
}

/// A block-built mark: rows top to bottom; '#' hull, 'o' pale metal, 'e' the
/// swarm's light, '+' a bar's lit block, '-' a bar's unlit block.
const FLOCK_MARK: [&str; 5] = ["o...o", "##.##", ".###.", "..#..", "..e.."];
const SECTOR_MARK: [&str; 5] = ["o..o..o", "##.#.##", ".#####.", "..#.#..", "..e.e.."];
const HAULER_MARK: [&str; 3] = [".###.", "#ccc#", ".###."];

#[allow(clippy::too_many_arguments)]
fn draw(layer: Res<Layer>, mut meshes: ResMut<Assets<Mesh>>, view: Res<View>, run: Option<Res<crate::Run>>, fleet: Res<crate::drones::Fleet>, lights: Res<crate::lights::Lights>, time: Res<Time<Real>>, mode: Res<Mode>) {
    let Some(mut mesh) = meshes.get_mut(&layer.0) else { return };
    let (mut pos, mut col): (Vec<[f32; 3]>, Vec<[f32; 4]>) = match (mesh.remove_attribute(Mesh::ATTRIBUTE_POSITION), mesh.remove_attribute(Mesh::ATTRIBUTE_COLOR)) {
        (Some(VertexAttributeValues::Float32x3(mut p)), Some(VertexAttributeValues::Float32x4(mut c))) => {
            p.clear();
            c.clear();
            (p, c)
        }
        _ => (Vec::new(), Vec::new()),
    };
    let v = *view;
    let fade = smooth((v.mpp - FADE_FROM) / (FADE_TO - FADE_FROM));
    if let (Some(run), true) = (&run, fade > 0.0) {
        let (hubs, haulers, heights) = {
            let out = run.0.out.lock();
            (out.hubs.clone(), out.haulers.clone(), out.heights.as_ref().map(|h| h.1.clone()))
        };
        let info = mode.info || crate::tune::screen("far_info", 0.0) >= 0.5;
        let real = time.elapsed_secs_f64();
        let now = fleet.clock;
        let lc = lights.rgb();
        let (l, b, r, t) = v.bounds();
        let light = crate::fx::LIGHT.lock().ok().and_then(|l| l.clone());
        let (fx0, fy0) = ((v.w as f32 * 0.5).fract(), (v.h as f32 * 0.5).fract());
        let mut quad = |cx: f32, cy: f32, side: f32, c: [f32; 4]| {
            let ax = (cx - 0.5 * side - fx0).round() + fx0;
            let ay = (cy - 0.5 * side - fy0).round() + fy0;
            pos.extend_from_slice(&[[ax, ay, 0.0], [ax + side, ay, 0.0], [ax + side, ay + side, 0.0], [ax, ay, 0.0], [ax + side, ay + side, 0.0], [ax, ay + side, 0.0]]);
            col.extend_from_slice(&[c; 6]);
        };
        let lit = |m: Metal, g: f32, x: f64, y: f64| -> [f32; 4] {
            let mut c = crate::machines::lin(m.rgb(g));
            if let Some(add) = light.as_ref().and_then(|lf| lf.at(x, y)) {
                for k in 0..3 {
                    c[k] += add[k];
                }
            }
            c
        };
        let eye = |k: f32| crate::machines::lin([lc[0] * k, lc[1] * k, lc[2] * k]);
        // The ground's height in a direction (the highest ground there).
        let ground = |a: f64, guess: f64| -> f64 {
            match &heights {
                Some(h) if !h.is_empty() => {
                    let n = h.len();
                    let tt = a.rem_euclid(TAU) / TAU * n as f64;
                    let i = tt.floor() as usize % n;
                    let f = tt - tt.floor();
                    h[i] as f64 * (1.0 - f) + h[(i + 1) % n] as f64 * f
                }
                _ => guess,
            }
        };
        let g = crate::look::grid_m(&v);
        let side = (g / v.mpp).round().max(1.0) as f32;
        let presence = crate::tune::screen("far_presence", 12.0);
        // A mark of blocks (info view): its middle at screen point p.
        let mark = |quad: &mut dyn FnMut(f32, f32, f32, [f32; 4]), rows: &[&str], p: Vec2, key: u64, bar: Option<f64>, fill: Option<[f32; 3]>, at: (f64, f64)| {
            let bpx = MARK_BLOCK_PX;
            let (w, h) = (rows[0].len() as f32, rows.len() as f32);
            for (j, row) in rows.iter().enumerate() {
                for (i, ch) in row.bytes().enumerate() {
                    let gr = unit(key, (j * 16 + i) as i64) as f32;
                    let c = match ch {
                        b'#' => lit(Metal::Armour, gr, at.0, at.1),
                        b'o' => lit(Metal::Bone, gr, at.0, at.1),
                        b'e' => eye(crate::lights::Lights::glimmer(real, key)),
                        b'c' => match fill {
                            Some(f) => crate::machines::lin(f),
                            None => lit(Metal::Dark, gr, at.0, at.1),
                        },
                        _ => continue,
                    };
                    quad(p.x + (i as f32 - 0.5 * w + 0.5) * bpx, p.y + (0.5 * h - j as f32 - 0.5) * bpx, bpx, c);
                }
            }
            // How full, as a bar under it.
            if let Some(share) = bar {
                let n = rows[0].len();
                let on = ((share * n as f64).ceil() as usize).clamp(1, n);
                for i in 0..n {
                    let c = if i < on { lit(Metal::Light, 0.5, at.0, at.1) } else { lit(Metal::Dark, 0.5, at.0, at.1) };
                    quad(p.x + (i as f32 - 0.5 * w + 0.5) * bpx, p.y - (0.5 * h + 1.5) * bpx, bpx, c);
                }
            }
        };
        let mut glows = 0u32;
        // (Info: the biggest first, so where marks would crowd the screen
        // the fuller flock's is the one shown.)
        let mut hubs = hubs;
        if info {
            hubs.sort_by(|a, b| b.3.cmp(&a.3));
        }
        let mut taken: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();
        for &(x, y, kind, n) in &hubs {
            if !(kind == 0 || kind == 3) || n == 0 {
                continue;
            }
            let stretch = if kind == 3 { SECTOR_M } else { 2.0 * FLOCK_REACH_M };
            if x < l - stretch || x > r + stretch || y < b - stretch || y > t + stretch {
                continue;
            }
            let key = dft_sim::noise::hash((x * 0.1).round() as i64 as u64, (y * 0.1).round() as i64, kind as i64, 0xFA11);
            let a0 = y.atan2(x);
            let r_site = x.hypot(y).max(1.0);
            if info {
                let rows: &[&str] = if kind == 3 { &SECTOR_MARK } else { &FLOCK_MARK };
                // (A flock's bar: of a full flock's 300; a sector's: of what
                // its ground has room for, about 6 a metre.)
                let full = if kind == 3 { SECTOR_M * 6.0 } else { 300.0 };
                let up = (a0.cos(), a0.sin());
                let lift = if kind == 3 { 60.0 } else { 0.0 };
                let p = v.to_screen(x + up.0 * lift, y + up.1 * lift);
                let cell = ((p.x / MARK_APART_PX).floor() as i32, (p.y / MARK_APART_PX).floor() as i32);
                if (-1..=1).any(|dx| (-1..=1).any(|dy| taken.contains(&(cell.0 + dx, cell.1 + dy)))) {
                    continue;
                }
                taken.insert(cell);
                mark(&mut quad, rows, p, key, Some((n as f64 / full).min(1.0)), None, (x, y));
                continue;
            }
            // Pretty: its glow.
            let glim = crate::lights::Lights::glimmer(real, key) as f64;
            if glows < 600 {
                glows += 1;
                let reach = (stretch * 0.35 + 8.0 * (n as f64).sqrt()).min(1400.0);
                crate::fx::emit(x, y, reach, [lc[0] * 255.0, lc[1] * 255.0, lc[2] * 255.0], ((0.3 + 0.03 * (n as f64).sqrt()).min(1.0) * (0.6 + 0.4 * glim) * fade) as f32);
            }
            // Its crust: as thick as its cutters make it, thinning to its
            // ends, its texture crawling one way along the ground.
            let thick = n as f64 * CUTTER_M2 * presence / stretch;
            let rows = ((thick / g).ceil() as i64).clamp(2, ROWS_MOST);
            let p_fill = (thick / (rows as f64 * g)).min(1.0);
            let way = if unit(key, 1) < 0.5 { 1.0 } else { -1.0 };
            let steps = (stretch / g).ceil() as i64;
            for i in 0..=steps {
                let s = -0.5 * stretch + i as f64 * g;
                let a = a0 + s / r_site;
                let (ux, uy) = (a.cos(), a.sin());
                // (On the ground under it: a flock hovers about 50 m over
                // its ground, a sector's mark 20 m; never above the highest
                // ground that way.)
                let gr = ground(a, r_site).min(r_site - if kind == 3 { 20.0 } else { 50.0 });
                let taper = (1.0 - (2.0 * s / stretch).powi(2)).max(0.0).sqrt();
                // (The texture's column, carried along the ground.)
                let column = ((s * way + CRAWL_MPS * real) / g).floor() as i64;
                for j in 0..rows {
                    let rr = gr + (j as f64 + 0.5) * g;
                    let (wx, wy) = (ux * rr, uy * rr);
                    if wx < l - g || wx > r + g || wy < b - g || wy > t + g {
                        continue;
                    }
                    let h = dft_sim::noise::hash(key, column, j, 0xFA13);
                    // (Thinner higher up, so its top is ragged.)
                    let p_here = p_fill * taper * (1.0 - 0.25 * j as f64 / rows as f64) * fade;
                    if dft_sim::noise::unit(h) >= p_here {
                        continue;
                    }
                    let (sx, sy) = ((wx / g).floor() * g + 0.5 * g, (wy / g).floor() * g + 0.5 * g);
                    let sp = v.to_screen(sx, sy);
                    let c = if h % EYE_ONE_IN == 0 {
                        eye(crate::lights::Lights::glimmer(real, h))
                    } else {
                        let step = [Metal::Armour, Metal::Strut, Metal::Bone, Metal::Light][((j as f64 + unit(h, 2) * 1.5) as usize).min(3)];
                        lit(step, unit(h, 3) as f32, wx, wy)
                    };
                    quad(sp.x, sp.y, side, c);
                }
            }
        }
        // The haulers in flight.
        for hl in &haulers {
            if !matches!(hl.state, HaulerState::Lifting | HaulerState::Returning) || hl.t1 <= hl.t0 {
                continue;
            }
            let p = hl.at(now);
            let far = |q: (f64, f64)| q.0 < l - 200.0 || q.0 > r + 200.0 || q.1 < b - 200.0 || q.1 > t + 200.0;
            if far(p) && far(hl.from) && far(hl.to) {
                continue;
            }
            if info {
                if !far(p) {
                    let amber = [0.86f32, 0.62, 0.22];
                    let f = hl.fill.clamp(0.0, 1.0);
                    let dark = Metal::Dark.rgb(0.3);
                    mark(&mut quad, &HAULER_MARK, v.to_screen(p.0, p.1), hl.id as u64, None, Some([dark[0] + (amber[0] - dark[0]) * f, dark[1] + (amber[1] - dark[1]) * f, dark[2] + (amber[2] - dark[2]) * f]), p);
                }
                continue;
            }
            // Its thread: dots along its whole flight, running its way.
            let dur = hl.t1 - hl.t0;
            let march = (real * 0.35).fract();
            for k in 0..THREAD_DOTS {
                let q = (k as f64 + march) / THREAD_DOTS as f64;
                let d = hl.at(hl.t0 + q * dur);
                if far(d) {
                    continue;
                }
                let sp = v.to_screen(d.0, d.1);
                let mut c = lit(Metal::Sinew, 0.5, d.0, d.1);
                c[3] = (0.75 * fade) as f32;
                quad(sp.x, sp.y, 1.0, c);
            }
            // Itself: a bright bead with a short tail.
            for k in 0..4 {
                let d = hl.at((now - BEAD_TAIL_S * k as f64 / 4.0).max(hl.t0));
                if far(d) {
                    continue;
                }
                let sp = v.to_screen(d.0, d.1);
                let mut c = eye(1.0 - 0.22 * k as f32);
                c[3] = fade as f32;
                quad(sp.x, sp.y, if k == 0 { 2.0 } else { 1.0 }, c);
            }
        }
    }
    if pos.is_empty() {
        pos.extend_from_slice(&[[0.0; 3]; 3]);
        col.extend_from_slice(&[[0.0; 4]; 3]);
    }
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
}
