//! The Gateway's map: a crude 3D map of the local star sector, the next targets among its stars
//! (Benjamin, 23 Dec 2026: "make it a crude 3d galaxy map with planet selection a la the Spore new
//! game selection screen ... the amount of information can be isolated to one window after mousing
//! over the potential target in the galaxy map ... limit the initial distance to 100ly and zoom the
//! galaxy (hopefully the same one you already genrated as a background) to the local star sector.
//! Later missions will expand this view").
//!
//! It opens on the whole galaxy (the same model galaxy.rs paints the sky from, seen from above:
//! its old light, young arms and dust), the master swarm's place in it marked, and zooms in over a
//! few seconds to the sector within 100 LY of home: its stars, rings at 25, 50 and 100 LY in the
//! galactic plane, and the three bodies on offer as marked stars on stems to the plane. Drag turns
//! it, the wheel zooms. Hovering a target opens its one window (a slice of the body turning,
//! everything the survey knows); a click picks it, and SEND sends the starter swarm.
use crate::campaign::Campaign;
use crate::home::HomeArt;
use crate::homepages::{DIM, FAINT, INK, SHADOW, WARN, block_button, c32, frame, grade_colour, mins};
use bevy_egui::egui::{self, Color32, Pos2, Rect, pos2, vec2};
use dft_sim::master::Target;
use dft_sim::noise::{hash, unit};
use std::sync::{Arc, Mutex};


/// Light-years in a kiloparsec.
const LY_PER_KPC: f64 = 3261.6;
/// The nearer star fields between the galaxy and the sector, one a power of ten nearer than the
/// last (radius LY, half thickness LY, stars), so detail keeps arriving all through the zoom.
const LAYERS: [(f64, f64, usize); 2] = [(4000.0, 450.0, 6000), (1200.0, 160.0, 4000)];

/// How many stars draw the galaxy.
const GAL_STARS: usize = 60_000;
/// The sector's view distance (LY) and the galaxy's at the start of the zoom.
const SECTOR_D: f64 = 185.0;
const GALAXY_D: f64 = 105_000.0;
/// How long the zoom in takes (s).
const ZOOM_S: f64 = 3.0;

/// The map's state between frames.
#[derive(Default)]
pub struct MapState {
    pub opened: Option<f64>,
    yaw: f64,
    pitch: f64,
    zoom: f64,
    galaxy: Arc<Mutex<Option<Arc<Vec<([f32; 3], [u8; 3], f32)>>>>>,
    galaxy_asked: bool,
    /// The galaxy's nebulae, clusters and dwarfs (galaxy.rs `features`, the same the sky shows).
    feats: Option<Arc<Vec<crate::galaxy::Feature>>>,
    hovered: Option<usize>,
    /// When the page was last drawn (a gap means it was opened again: the zoom replays).
    seen: f64,
    /// Each target's surface map (by name and survey level), made on a worker thread, and the
    /// sphere's texture.
    maps: Arc<Mutex<std::collections::HashMap<String, Arc<Vec<[u8; 3]>>>>>,
    asked: std::collections::HashSet<String>,
    turned: std::collections::HashMap<String, egui::TextureHandle>,
}

/// The surface map's size (equirectangular, longitude across).
const MAP_W: usize = 256;
const MAP_H: usize = 128;

/// A body's surface map, from the generator itself (`Planet::surface_material`): each point of a
/// sphere of the body's radius read off the plane by one of three projections, picked per texel
/// with odds by how square-on it faces (dithered, no blended seams; each hemisphere its own patch
/// of the plane), the skin 3 m down. At low survey levels coarser, with unknown cells.
fn surface_map(p: &dft_sim::planet::Planet, level: u32, seed: u64) -> Vec<[u8; 3]> {
    use rayon::prelude::*;
    let r = p.radius;
    let unknown = match level {
        0 => 0.3,
        1 => 0.15,
        2 => 0.06,
        _ => 0.0,
    };
    let oil = crate::parts::OIL[1];
    let oil = [(oil[0] * 255.0) as u8, (oil[1] * 255.0) as u8, (oil[2] * 255.0) as u8];
    (0..MAP_W * MAP_H)
        .into_par_iter()
        .map(|n| {
            let (i, j) = (n % MAP_W, n / MAP_W);
            // (Unsurveyed ground in patches, not salt and pepper.)
            {
                let lon = (i as f64 + 0.5) / MAP_W as f64 * std::f64::consts::TAU;
                let lat = std::f64::consts::FRAC_PI_2 - (j as f64 + 0.5) / MAP_H as f64 * std::f64::consts::PI;
                let sv = [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()];
                let n = dft_sim::noise::fbm(seed ^ 0x5CA, sv[0] * 2.2 + sv[2] * 0.9 + 5.0, sv[1] * 2.2 - sv[2] * 1.3 + 5.0, 3);
                if unknown > 0.0 && n < 0.27 + 0.4 * unknown {
                    // (No data: a grey hatch over oil, so it reads as unsurveyed, not a hole or a sea.)
                    return if (i + j) % 2 == 0 { [74, 72, 70] } else { [oil[0] + 16, oil[1] + 16, oil[2] + 16] };
                }
            }
            // (The commonest of five samples over the texel: one cell every 12 m would speckle.)
            let mut seen: [(u16, u8); 5] = [(u16::MAX, 0); 5];
            for (si, (ox, oy)) in [(0.5, 0.5), (0.2, 0.25), (0.8, 0.3), (0.3, 0.8), (0.75, 0.75)].iter().enumerate() {
                let lon = (i as f64 + ox) / MAP_W as f64 * std::f64::consts::TAU;
                let lat = std::f64::consts::FRAC_PI_2 - (j as f64 + oy) / MAP_H as f64 * std::f64::consts::PI;
                let sv = [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()];
                let w: Vec<f64> = sv.iter().map(|v| v.abs().powi(4)).collect();
                let pick = h(seed, i as i64, j as i64 * 8 + si as i64, 0x5CB) * (w[0] + w[1] + w[2]);
                let axis = if pick < w[0] { 0 } else if pick < w[0] + w[1] { 1 } else { 2 };
                let (a, b) = match axis {
                    0 => (sv[1], sv[2]),
                    1 => (sv[2], sv[0]),
                    _ => (sv[0], sv[1]),
                };
                let side = if sv[axis] < 0.0 { 1usize } else { 0 };
                let off = [(0.0, 0.0), (2.6, 0.9)][side];
                let (x, y) = ((r * (a * 0.95 + off.0 + axis as f64 * 0.37)).floor() as i64, (r * (b * 0.95 + off.1 - axis as f64 * 0.29)).floor() as i64);
                // (The skin's depth wanders, so bedrock shows through in places, as on crater
                // floors; mostly the top few metres.)
                let dn = dft_sim::noise::fbm(seed ^ 0x5CC, sv[0] * 3.1 + sv[2] * 1.7 + 9.0, sv[1] * 3.1 - sv[2] * 0.6 + 9.0, 3);
                let depth = 2.0 + 60.0 * ((dn - 0.52) / 0.2).clamp(0.0, 1.0).powi(2);
                let m = p.surface_material(x, y, depth);
                if let Some(e) = seen.iter_mut().find(|e| e.0 == m) {
                    e.1 += 1;
                } else if let Some(e) = seen.iter_mut().find(|e| e.1 == 0) {
                    *e = (m, 1);
                }
            }
            let m = seen.iter().max_by_key(|e| e.1).map_or(0, |e| e.0);
            // The ground's grain, as each cell has in the game.
            let c = dft_sim::render::shade(p, m, 0.0);
            let g = 0.86 + 0.26 * h(seed, i as i64, j as i64, 0x5CD);
            [(c[0] as f64 * g).min(255.0) as u8, (c[1] as f64 * g).min(255.0) as u8, (c[2] as f64 * g).min(255.0) as u8]
        })
        .collect()
}

fn h(seed: u64, a: i64, b: i64, k: u64) -> f64 {
    unit(hash(seed, a, b, k))
}

/// The galaxy as stars (Spore's way: a cloud of points, so it zooms cleanly and stays in blocks),
/// sampled from the model the sky is painted from: positions in kpc from its middle, a colour
/// from old and young light, dimmed by dust, and a size.
fn galaxy_stars(seed: u64) -> Vec<([f32; 3], [u8; 3], f32)> {
    let g = crate::galaxy::Galaxy::new(seed);
    let mut out = Vec::with_capacity(GAL_STARS);
    let mut k = 0i64;
    let r = g.radius * 1.15;
    while out.len() < GAL_STARS && k < GAL_STARS as i64 * 120 {
        k += 1;
        let x = (h(seed, k, 1, 0x9A1) * 2.0 - 1.0) * r;
        let y = (h(seed, k, 2, 0x9A1) * 2.0 - 1.0) * r;
        let gz = (h(seed, k, 3, 0x9A1) + h(seed, k, 4, 0x9A1) + h(seed, k, 5, 0x9A1) - 1.5) * 1.4;
        let rr = (x * x + y * y).sqrt();
        let z = gz * g.h * (1.0 + 2.5 * (-rr / g.rb).exp());
        let (old, young, dust) = g.at([x, y, z]);
        // (Weighted to the young light, which is where the arms are; the old disc and bulge would
        // swamp them.)
        let w = (old * 0.35 + young * 3.5) / 3.0;
        if h(seed, k, 6, 0x9A1) > w {
            continue;
        }
        let t = (-dust * 0.25).exp();
        let yshare = young / (old + young).max(1e-9);
        // (The Hubble palette's light: young stars teal, the bulge gold.)
        let c = if h(seed, k, 7, 0x9A1) < yshare * 0.7 {
            [100.0, 215.0, 235.0]
        } else if rr < g.rb * 1.5 {
            [255.0, 205.0, 125.0]
        } else {
            [240.0, 215.0, 170.0]
        };
        let b = (0.45 + 0.55 * h(seed, k, 8, 0x9A1)) * (0.4 + 0.6 * t);
        let size = if h(seed, k, 9, 0x9A1) < 0.04 { 2.0 } else { 1.0 };
        out.push(([x as f32, y as f32, z as f32], [(c[0] * b) as u8, (c[1] * b) as u8, (c[2] * b) as u8], size));
    }
    out
}

/// A camera orbiting home: where a point (LY, galactic frame, z up) falls on screen, and how far.
struct Cam {
    pos: [f64; 3],
    f: [f64; 3],
    r: [f64; 3],
    u: [f64; 3],
    focal: f64,
    c: Pos2,
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt().max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}

impl Cam {
    fn new(yaw: f64, pitch: f64, d: f64, area: Rect) -> Cam {
        let pos = [d * pitch.cos() * yaw.cos(), d * pitch.cos() * yaw.sin(), d * pitch.sin()];
        let f = norm([-pos[0], -pos[1], -pos[2]]);
        let r = norm(cross(f, [0.0, 0.0, 1.0]));
        let u = cross(r, f);
        Cam { pos, f, r, u, focal: area.height() as f64 * 0.95, c: area.center() }
    }
    fn at(&self, p: [f64; 3]) -> Option<(Pos2, f64)> {
        let d = sub(p, self.pos);
        let z = dot(d, self.f);
        if z < 1.0 {
            return None;
        }
        let (x, y) = (dot(d, self.r), dot(d, self.u));
        Some((pos2(self.c.x + (x / z * self.focal) as f32, self.c.y - (y / z * self.focal) as f32), z))
    }
}

/// A target's place in the sector (LY): its distance, in a direction from its seed.
fn target_pos(t: &Target) -> [f64; 3] {
    let az = h(t.seed, 1, 0, 0x5A7) * std::f64::consts::TAU;
    let el = (h(t.seed, 2, 0, 0x5A7) - 0.5) * 0.7;
    [t.ly * el.cos() * az.cos(), t.ly * el.cos() * az.sin(), t.ly * el.sin()]
}

/// A field star's colour: dim and mostly cold (ION 3-4, steel), the rest the darkest fire steps,
/// never the bright warm ones, so a warm, bright, spiked star always means a destination (the
/// director's answers, round 2).
fn star_colour(u: f64) -> Color32 {
    let ion = crate::energy_art::ION.0;
    let fire = crate::energy_art::FIRE.0;
    let (c, k) = if u < 0.35 {
        (ion[3], 0.75)
    } else if u < 0.6 {
        (ion[4], 0.9)
    } else if u < 0.75 {
        ([0.42, 0.44, 0.46], 0.9)
    } else if u < 0.9 {
        (fire[5], 0.6)
    } else {
        (fire[6], 0.9)
    };
    Color32::from_rgb((c[0] * 255.0 * k) as u8, (c[1] * 255.0 * k) as u8, (c[2] * 255.0 * k) as u8)
}

fn sq(painter: &egui::Painter, p: Pos2, s: f32, c: Color32) {
    let s = s.round().max(1.0);
    painter.rect_filled(Rect::from_min_size(pos2((p.x - s / 2.0).round(), (p.y - s / 2.0).round()), vec2(s, s)), 0.0, c);
}

/// The Gateway's page: the map, and the target window. Returns a target when SEND is pressed.
pub fn page(ui: &mut egui::Ui, screen: Rect, c: &mut Campaign, art: &mut HomeArt, now: f64) -> Option<Target> {
    let lvl = c.master.level("survey");
    let sub_line = format!("LOCAL SECTOR  100 LY   SURVEY {}   {} SAMPLES   WARP {:.2}", lvl, c.spec().survey.samples[(lvl as usize).min(5)], c.master.warp(c.spec()));
    let (area, bpx) = frame(ui, screen, "GATEWAY", &sub_line);
    let st = &mut art.map;
    // (The zoom plays every time the page is opened: Benjamin, 23 Dec.)
    if st.opened.is_none() || now - st.seen > 0.5 {
        st.opened = Some(now);
    }
    st.seen = now;
    let opened = st.opened.unwrap_or(now);
    if !st.galaxy_asked {
        st.galaxy_asked = true;
        st.yaw = 0.6;
        st.pitch = 0.55;
        st.zoom = 1.0;
        let slot = st.galaxy.clone();
        std::thread::spawn(move || {
            *slot.lock().unwrap() = Some(Arc::new(galaxy_stars(crate::galaxy::HOME_GALAXY)));
        });
    }
    let gstars = st.galaxy.lock().unwrap().clone();
    let feats = st.feats.get_or_insert_with(|| Arc::new(crate::galaxy::Galaxy::new(crate::galaxy::HOME_GALAXY).features())).clone();
    // The view: drag turns it, the wheel zooms; it turns slowly by itself.
    let resp = ui.allocate_rect(area, egui::Sense::click_and_drag());
    if resp.dragged() {
        let d = resp.drag_delta();
        st.yaw -= d.x as f64 * 0.006;
        st.pitch = (st.pitch + d.y as f64 * 0.006).clamp(0.08, 1.45);
    } else {
        st.yaw += 0.04 * ui.ctx().input(|i| i.stable_dt as f64);
    }
    if resp.hovered() {
        let scroll = ui.ctx().input(|i| i.smooth_scroll_delta.y) as f64;
        st.zoom = (st.zoom * (-scroll * 0.002).exp()).clamp(0.45, 2.5);
    }
    // The zoom in from the whole galaxy to the sector.
    // (DFT_MAP_AT=s holds the zoom at s seconds in, for filming.)
    let since = std::env::var("DFT_MAP_AT").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(now - opened);
    let u = (since / ZOOM_S).clamp(0.0, 1.0);
    let e = u * u * (3.0 - 2.0 * u);
    let d = (GALAXY_D.ln() + ((SECTOR_D * st.zoom).ln() - GALAXY_D.ln()) * e).exp();
    let pitch = 1.25 + (st.pitch - 1.25) * e;
    let cam = Cam::new(st.yaw, pitch, d, area);
    let painter = ui.painter().with_clip_rect(area);
    let seed = c.master.seed;
    // ---- The galaxy from above, in its plane (fading as the sector fills the view).
    let gfade = (((d / 3000.0).ln() / (GALAXY_D / 3000.0).ln()).clamp(0.0, 1.0) * 0.6 + 0.4) as f32;
    let home_kpc = {
        let g = crate::galaxy::Galaxy::new(crate::galaxy::HOME_GALAXY);
        crate::galaxy::Spot::for_body(&g, seed).pos
    };
    if let Some(gs) = &gstars {
        // One mesh of squares; the stars near home give way to the sector's own.
        let mut mesh = egui::Mesh::default();
        let near = (LAYERS[0].0 * 0.8 / LY_PER_KPC) as f32;
        let hk = [home_kpc[0] as f32, home_kpc[1] as f32, home_kpc[2] as f32];
        for (p, col, size) in gs.iter() {
            let d3 = [p[0] - hk[0], p[1] - hk[1], p[2] - hk[2]];
            // (Only once the nearer fields have come in: before that they would leave a hole.)
            if d < LAYERS[0].0 * 6.0 && d3[0].abs() < near && d3[1].abs() < near && d3[2].abs() < near {
                continue;
            }
            let ly = [d3[0] as f64 * LY_PER_KPC, d3[1] as f64 * LY_PER_KPC, d3[2] as f64 * LY_PER_KPC];
            let Some((sp, _)) = cam.at(ly) else { continue };
            if !area.expand(4.0).contains(sp) {
                continue;
            }
            let c = Color32::from_rgb((col[0] as f32 * gfade) as u8, (col[1] as f32 * gfade) as u8, (col[2] as f32 * gfade) as u8);
            let s = *size;
            let r = Rect::from_min_size(pos2(sp.x.round(), sp.y.round()), vec2(s, s));
            mesh.add_colored_rect(r, c);
        }
        painter.add(egui::Shape::mesh(mesh));
    }
    // The galaxy's features where they are: nebulae as clouds of blocks (emission red, reflection
    // blue, dark clouds blotting out what is behind, planetary shells, remnants), giant complexes
    // along the arms, open and globular clusters as knots of stars, dwarf galaxies circling it.
    {
        use crate::galaxy::Kind;
        let mut mesh = egui::Mesh::default();
        let hk = home_kpc;
        for f in feats.iter() {
            let ly = [(f.pos[0] - hk[0]) * LY_PER_KPC, (f.pos[1] - hk[1]) * LY_PER_KPC, (f.pos[2] - hk[2]) * LY_PER_KPC];
            let Some((sp, depth)) = cam.at(ly) else { continue };
            let rad = (f.size * LY_PER_KPC / depth * cam.focal) as f32;
            if !area.expand(rad.min(300.0) + 4.0).contains(sp) {
                continue;
            }
            let fade = gfade.max(0.5) * f.bright as f32;
            let (col, cloud): ([f32; 3], bool) = match f.kind {
                Kind::Emission | Kind::Complex => ([1.0, 0.32, 0.36], true),
                Kind::Reflection => ([0.42, 0.58, 1.0], true),
                Kind::Dark => ([0.02, 0.02, 0.03], true),
                Kind::Planetary => ([0.35, 1.0, 0.8], false),
                Kind::Remnant => ([1.0, 0.5, 0.42], false),
                Kind::Open => ([0.75, 0.85, 1.0], false),
                Kind::Globular => ([1.0, 0.9, 0.7], false),
                Kind::Dwarf => ([0.8, 0.82, 0.92], false),
            };
            let c8 = |k: f32| Color32::from_rgb((col[0] * 255.0 * k) as u8, (col[1] * 255.0 * k) as u8, (col[2] * 255.0 * k) as u8);
            let rect = |mesh: &mut egui::Mesh, p: Pos2, s: f32, c: Color32| mesh.add_colored_rect(Rect::from_min_size(pos2(p.x.round(), p.y.round()), vec2(s, s)), c);
            if rad < 1.2 {
                // Too small to see as more than a point: the clusters and shells show as one.
                if matches!(f.kind, Kind::Globular | Kind::Complex) || (matches!(f.kind, Kind::Planetary | Kind::Open) && depth < 3000.0) {
                    let c = if f.kind == Kind::Complex {
                        let hc = crate::galaxy::hubble(0.45 + 0.3 * dft_sim::noise::unit(f.seed) );
                        Color32::from_rgb((hc[0] * 255.0 * fade as f64) as u8, (hc[1] * 255.0 * fade as f64) as u8, (hc[2] * 255.0 * fade as f64) as u8)
                    } else {
                        c8(0.8 * fade)
                    };
                    rect(&mut mesh, sp, if f.kind == Kind::Complex { 2.0 } else { 1.0 }, c);
                }
                continue;
            }
            let rad = rad.min(300.0);
            // (Clusters and dwarfs are stars: single-pixel points, however near.)
            let b = if matches!(f.kind, Kind::Globular | Kind::Open | Kind::Dwarf) { (rad / 30.0).clamp(1.0, 2.0).round() } else { (rad / 8.0).clamp(1.0, 6.0).round() };
            let n = (rad * 1.3 / b).ceil() as i64;
            for j in -n..=n {
                for i in -n..=n {
                    let (dx, dy) = (i as f32 * b, j as f32 * b);
                    let rr = (dx * dx + dy * dy).sqrt() / rad;
                    if rr > 1.3 {
                        continue;
                    }
                    let nz = dft_sim::noise::fbm(f.seed, i as f64 * 0.32, j as f64 * 0.32, 3) as f32;
                    let a = if cloud {
                        ((1.0 - rr) * 1.4 + (nz - 0.5) * 1.8).clamp(0.0, 1.0)
                    } else if matches!(f.kind, Kind::Planetary | Kind::Remnant) {
                        // A shell: bright at its rim, filaments for a remnant.
                        let shell = (1.0 - ((rr - 0.85) / 0.2).abs()).clamp(0.0, 1.0);
                        if f.kind == Kind::Remnant { shell * ((nz - 0.42) * 4.0).clamp(0.0, 1.0) } else { shell }
                    } else {
                        // A cluster: stars, densest at its middle.
                        let h = dft_sim::noise::unit(dft_sim::noise::hash(f.seed, i, j, 0xC1));
                        let (pw, k) = match f.kind {
                            Kind::Globular => (1.2, 0.8),
                            Kind::Dwarf => (0.8, 0.3),
                            _ => (2.5, 0.8),
                        };
                        if rr <= 1.0 && h < (1.0 - rr).max(0.0).powf(pw) as f64 * k { if f.kind == Kind::Dwarf { 0.5 } else { 1.0 } } else { 0.0 }
                    };
                    if a < 0.15 {
                        continue;
                    }
                    // (Stepped: four levels, no smooth gradient.)
                    let step = (a * 4.0).ceil() / 4.0;
                    let c = if f.kind == Kind::Dark {
                        Color32::from_rgba_unmultiplied(4, 4, 6, (230.0 * step * gfade.max(0.4)) as u8)
                    } else {
                        let k = step * fade;
                        // (The Hubble palette by place in the cloud: core blue, body gold, edge
                        // rust; reflection nebulae blue; shells blue inside, orange at the rim.)
                        let hc = match f.kind {
                            Kind::Emission | Kind::Complex => crate::galaxy::hubble((rr as f64) * 0.55 + 0.15 + (nz as f64 - 0.5) * 2.4),
                            Kind::Reflection => crate::galaxy::hubble(((rr as f64) * 0.55 + 0.15 + (nz as f64 - 0.5) * 2.4) * 0.35),
                            Kind::Planetary => crate::galaxy::hubble(if rr > 0.9 { 0.85 } else { 0.12 }),
                            Kind::Remnant => crate::galaxy::hubble(0.2 + 0.75 * (rr as f64 + (nz as f64 - 0.5) * 0.6)),
                            _ => [col[0] as f64, col[1] as f64, col[2] as f64],
                        };
                        Color32::from_rgba_unmultiplied((hc[0] * 255.0) as u8, (hc[1] * 255.0) as u8, (hc[2] * 255.0) as u8, (255.0 * k * 0.8).min(255.0) as u8)
                    };
                    rect(&mut mesh, sp + vec2(dx, dy), b, c);
                }
            }
        }
        painter.add(egui::Shape::mesh(mesh));
    }
    // Where home is, at the galaxy's scale.
    if let Some((hp, _)) = cam.at([0.0, 0.0, 0.0])
        && e < 0.9
    {
        let k = (1.0 - e / 0.9) as f32;
        let r = 10.0 + 30.0 * (1.0 - e as f32);
        for a in 0..4 {
            let ang = a as f32 * std::f32::consts::FRAC_PI_2 + now as f32 * 0.5;
            sq(&painter, hp + vec2(ang.cos(), ang.sin()) * r, 4.0, Color32::from_rgb((214.0 * k) as u8, (206.0 * k) as u8, (188.0 * k) as u8));
        }
        crate::blockfont::text(&painter, hp + vec2(r + 8.0, -6.0), egui::Align2::LEFT_CENTER, "MASTER SWARM", bpx, Color32::from_gray((200.0 * k) as u8), None);
    }
    // ---- The nearer fields: each skips the ball the next nearer one fills.
    {
        let mut mesh = egui::Mesh::default();
        for (li, (rad, thick, n)) in LAYERS.iter().enumerate() {
            let inner = LAYERS.get(li + 1).map_or(130.0, |l| l.0) * 0.8;
            // (Each field only as the camera nears it: from the whole galaxy it is a ball of dots.)
            let near = (1.0 - d / (rad * 12.0)).clamp(0.0, 1.0) as f32;
            if near <= 0.0 {
                continue;
            }
            for k in 0..*n as i64 {
                let r = rad * h(seed, k, 1 + li as i64 * 10, 0x57D).sqrt();
                if r < inner {
                    continue;
                }
                let a = h(seed, k, 2 + li as i64 * 10, 0x57D) * std::f64::consts::TAU;
                let z = (h(seed, k, 3 + li as i64 * 10, 0x57D) + h(seed, k, 4 + li as i64 * 10, 0x57D) - 1.0) * thick;
                let Some((sp, _)) = cam.at([r * a.cos(), r * a.sin(), z]) else { continue };
                if !area.expand(4.0).contains(sp) {
                    continue;
                }
                let col = star_colour(h(seed, k, 5 + li as i64 * 10, 0x57D)).gamma_multiply((0.55 + 0.45 * h(seed, k, 6, 0x57D)) as f32 * near);
                let s = if h(seed, k, 7, 0x57D) < 0.05 { 2.0 } else { 1.0 };
                mesh.add_colored_rect(Rect::from_min_size(pos2(sp.x.round(), sp.y.round()), vec2(s, s)), col);
            }
        }
        painter.add(egui::Shape::mesh(mesh));
    }
    // ---- The sector: its stars, its rings, home, the targets. Labels come in last, as the zoom
    // lands.
    let sfade = ((1.0 - (d / 1500.0)).clamp(0.0, 1.0)) as f32;
    let lfade = (((e - 0.85) / 0.15).clamp(0.0, 1.0)) as f32;
    if sfade > 0.0 {
        // Rings at 25, 50 and 100 LY in the galactic plane.
        for (ri, rr) in [25.0, 50.0, 100.0].iter().enumerate() {
            let n = 90;
            for i in 0..n {
                if i % 2 == 1 {
                    continue;
                }
                let a = i as f64 / n as f64 * std::f64::consts::TAU;
                if let Some((p, _)) = cam.at([rr * a.cos(), rr * a.sin(), 0.0]) {
                    sq(&painter, p, 2.0, Color32::from_rgb((70.0 * sfade + 25.0 * ri as f32 * sfade) as u8, (66.0 * sfade + 22.0 * ri as f32 * sfade) as u8, (60.0 * sfade + 18.0 * ri as f32 * sfade) as u8));
                }
            }
            if let Some((p, _)) = cam.at([*rr, 0.0, 0.0]) {
                crate::blockfont::text(&painter, p + vec2(4.0, 0.0), egui::Align2::LEFT_CENTER, &format!("{rr:.0} LY"), bpx * 0.8, Color32::from_gray((90.0 * lfade) as u8), None);
            }
        }
        // The sector's stars.
        let mut stars: Vec<(Pos2, f64, Color32, f32)> = Vec::new();
        for k in 0..900i64 {
            let r = 130.0 * h(seed, k, 1, 0x57A).sqrt();
            let a = h(seed, k, 2, 0x57A) * std::f64::consts::TAU;
            let z = (h(seed, k, 3, 0x57A) - 0.5) * 50.0 * (1.0 - r / 200.0);
            if let Some((p, depth)) = cam.at([r * a.cos(), r * a.sin(), z]) {
                let bright = h(seed, k, 4, 0x57A);
                let s = (1.0 + 3.0 * bright.powi(3)) as f32 * (SECTOR_D / depth).clamp(0.5, 2.0) as f32;
                stars.push((p, depth, star_colour(h(seed, k, 5, 0x57A)), s));
            }
        }
        stars.sort_by(|a, b| b.1.total_cmp(&a.1));
        for (p, _, col, s) in stars {
            sq(&painter, p, s, col.gamma_multiply(sfade * if st.hovered.is_some() { 0.7 } else { 1.0 }));
        }
        // Home: the master swarm, a knot of blocks in the swarm's light.
        if let Some((hp, _)) = cam.at([0.0, 0.0, 0.0]) {
            for k in 0..14 {
                let a = now * 0.8 + k as f64 * 0.45;
                let rr = 4.0 + 6.0 * h(seed, k, 9, 0x57B);
                sq(&painter, hp + vec2((a.cos() * rr) as f32, (a.sin() * rr * 0.6) as f32), 2.0, INK.gamma_multiply(sfade));
            }
            crate::blockfont::text(&painter, hp + vec2(14.0, 8.0), egui::Align2::LEFT_TOP, "HOME", bpx, DIM.gamma_multiply(lfade), None);
        }
    }
    // ---- The targets, and which one the pointer is over.
    let offers = match c.offer() {
        None => {
            let dots = ".".repeat(((now * 3.0) as usize) % 4);
            crate::blockfont::text(&painter, pos2(area.center().x, area.max.y - 30.0 * bpx), egui::Align2::CENTER_CENTER, &format!("LISTENING{dots}"), bpx * 1.5, DIM, None);
            return None;
        }
        Some(Err(e)) => {
            crate::blockfont::text(&painter, area.center(), egui::Align2::CENTER_CENTER, &e.to_uppercase(), bpx, WARN, None);
            return None;
        }
        Some(Ok(o)) => o,
    };
    let pointer = ui.ctx().pointer_hover_pos();
    let mut hovered = None;
    // (Labels keep off every destination star, not only off each other.)
    let mut placed: Vec<Rect> = offers.iter().filter_map(|o| cam.at(target_pos(&o.target)).map(|(p, _)| Rect::from_center_size(p, vec2(16.0 * bpx, 16.0 * bpx)))).collect();
    if let Some((hp, _)) = cam.at([0.0, 0.0, 0.0]) {
        placed.push(Rect::from_min_size(hp + vec2(-8.0, -8.0), vec2(14.0 * bpx + 16.0 + crate::blockfont::measure("HOME", bpx).x, 20.0 + 10.0 * bpx)));
    }
    let hovered_prev = st.hovered;
    // A dotted route from home to the target hovered or picked, its dots running outward.
    if lfade > 0.0
        && let Some(o) = hovered_prev.or(c.pick).and_then(|i| offers.get(i))
    {
        // (Beads of one block, one every four, moving outward at eight blocks a second; no line.)
        let tp = target_pos(&o.target);
        let b = (1.2 * bpx).round().max(2.0);
        if let (Some((p0, _)), Some((p1, _))) = (cam.at([0.0, 0.0, 0.0]), cam.at(tp)) {
            let len = (p1 - p0).length() / b;
            let n = (len / 4.0) as usize;
            let ion3 = crate::energy_art::ION.0[3];
            let col = Color32::from_rgb((ion3[0] * 255.0) as u8, (ion3[1] * 255.0) as u8, (ion3[2] * 255.0) as u8).gamma_multiply(lfade);
            for k in 0..n {
                let f = ((k as f64 * 4.0 + (now * 8.0) % 4.0) / len as f64).min(1.0);
                if let Some((p, _)) = cam.at([tp[0] * f, tp[1] * f, tp[2] * f]) {
                    sq(&painter, p, b, col);
                }
            }
        }
    }
    if lfade > 0.0 {
        for (i, o) in offers.iter().enumerate() {
            let tp = target_pos(&o.target);
            let Some((p, _)) = cam.at(tp) else { continue };
            // Its stem down to the plane.
            if let Some((base, _)) = cam.at([tp[0], tp[1], 0.0]) {
                let n = ((base - p).length() / 4.0) as usize;
                for k in 0..=n {
                    let q = p + (base - p) * (k as f32 / n.max(1) as f32);
                    sq(&painter, q, 1.5, Color32::from_gray(80));
                }
                sq(&painter, base, 3.0, Color32::from_gray(90));
            }
            let gc = grade_colour(&o.target.grade);
            let picked = c.pick == Some(i);
            // A destination: a diffraction-spike star (the director's answers, round 2): a 3x3 plus,
            // white at its middle, arms in its grade's colour, spikes on the axes as long as its
            // grade is good (none for F and D, 2 for C ... 7 for S++), two longer on hover.
            let lit = hovered_prev == Some(i) || picked;
            let b = (1.2 * bpx).round().max(2.0);
            let spikes = match o.target.grade.as_str() {
                "C" => 2,
                "B" => 3,
                "A" => 4,
                "S" => 5,
                "S+" => 6,
                "S++" => 7,
                _ => 0,
            } + if lit { 2 } else { 0 };
            for (dx, dy) in [(1.0f32, 0.0f32), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
                for k in 2..(2 + spikes) {
                    let fade = 1.0 - (k - 1) as f32 / (spikes as f32 + 1.5);
                    sq(&painter, p + vec2(dx, dy) * b * k as f32, b, gc.gamma_multiply(fade));
                }
                sq(&painter, p + vec2(dx, dy) * b, b, gc);
            }
            sq(&painter, p, b, Color32::from_rgb(255, 255, 240));
            let r = 6.0 * bpx + if lit { 2.0 * bpx } else { 0.0 };
            let tick = (1.2 * bpx).round().max(2.0);
            for (dx, dy) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let c0 = p + vec2(dx * r, dy * r);
                sq(&painter, c0, tick, if lit { INK } else { DIM });
                sq(&painter, c0 - vec2(dx * tick, 0.0), tick, if lit { INK } else { DIM });
                sq(&painter, c0 - vec2(0.0, dy * tick), tick, if lit { INK } else { DIM });
            }
            // Its label, moved down past any label already placed.
            let lw = crate::blockfont::measure(&o.target.name, bpx).x.max(60.0 * bpx);
            let mut at = p + vec2(r + 8.0, -12.0 * bpx);
            let mut lr = Rect::from_min_size(at, vec2(lw, 22.0 * bpx));
            let own = Rect::from_center_size(p, vec2(16.0 * bpx, 16.0 * bpx));
            while placed.iter().any(|q| *q != own && q.intersects(lr)) {
                at.y += 6.0 * bpx;
                lr = Rect::from_min_size(at, vec2(lw, 22.0 * bpx));
            }
            placed.push(lr);
            if (at.y - (p.y - 12.0 * bpx)).abs() > 1.0 {
                let (a0, a1) = (p + vec2(r, 0.0), at + vec2(-2.0, 10.0 * bpx));
                let n = ((a1 - a0).length() / (2.0 * bpx)) as usize;
                for k in 0..=n {
                    sq(&painter, a0 + (a1 - a0) * (k as f32 / n.max(1) as f32), (0.6 * bpx).round().max(1.0), FAINT);
                }
            }
            crate::blockfont::text(&painter, at, egui::Align2::LEFT_TOP, &o.target.name, bpx, INK, Some(SHADOW));
            crate::blockfont::text(&painter, at + vec2(0.0, 11.0 * bpx), egui::Align2::LEFT_TOP, &format!("{}  {:.1} LY", o.target.grade, o.target.ly), bpx * 0.85, gc, None);
            if pointer.is_some_and(|q| (q - p).length() < 9.0 * bpx) {
                hovered = Some(i);
            }
        }
    }
    if resp.clicked()
        && let Some(i) = hovered
    {
        c.pick = Some(i);
        c.msg = None;
    }
    st.hovered = hovered;
    // ---- The one window: the hovered target's, or the picked one's.
    let mut launch = None;
    // (DFT_MAP_PICK=i picks a target at the start, for filming.)
    if c.pick.is_none()
        && let Some(i) = std::env::var("DFT_MAP_PICK").ok().and_then(|v| v.parse::<usize>().ok())
    {
        c.pick = Some(i);
    }
    if let Some(i) = hovered.or(c.pick)
        && let Some(o) = offers.get(i)
    {
        let tp = target_pos(&o.target);
        let anchor = cam.at(tp).map(|(p, _)| p).unwrap_or(area.center());
        // Sized from its text: a header, the slice, four lines, the elements.
        let w = 150.0 * bpx;
        let rows = 16.0 + 25.0 + 6.0 + 42.0 + 9.0 * o.survey.elements.len() as f32 + 4.0;
        let room = area.height() - 46.0 * bpx;
        let size = (w - 16.0 * bpx).min(room - rows * bpx).max(40.0 * bpx);
        let hgt = rows * bpx + size;
        let mut r = Rect::from_min_size(anchor + vec2(40.0, -hgt * 0.3), vec2(w, hgt));
        if r.max.x > area.max.x {
            r = r.translate(vec2(-(w + 80.0), 0.0));
        }
        r = r.translate(vec2((area.min.x - r.min.x).max(0.0), (area.min.y - r.min.y).max(0.0) + (area.max.y - 46.0 * bpx - r.max.y).min(0.0)));
        window(&painter, ui, r, size, c, art, o, lvl, bpx, now);
    }
    // Send the starter swarm to the picked one.
    if let Some(i) = c.pick
        && let Some(o) = offers.get(i)
    {
        let kg = c.starter_kg();
        let t = o.target.clone();
        let (load, pulse) = c.master.launch_cost(c.spec(), &t, kg);
        let have = c.master.mass_kg();
        let can = load + pulse <= have;
        let by = area.max.y - 22.0 * bpx;
        crate::blockfont::text(ui.painter(), pos2(area.center().x, by - 4.0 * bpx), egui::Align2::CENTER_BOTTOM, &format!("STARTER SWARM {}  PULSE {}  HELD {}", crate::travel::mass(load), crate::travel::mass(pulse), crate::travel::mass(have)), bpx, if can { DIM } else { WARN }, None);
        let br = Rect::from_center_size(pos2(area.center().x, by + 8.0 * bpx), vec2(110.0 * bpx, 14.0 * bpx));
        if block_button(ui, br, &format!("SEND TO {}", t.name), bpx, can) {
            art.set_arrival(&o.planet);
            launch = Some(t);
        }
    } else if sfade > 0.3 {
        crate::blockfont::text(ui.painter(), pos2(area.center().x, area.max.y - 14.0 * bpx), egui::Align2::CENTER_CENTER, "HOVER A STAR  CLICK TO PICK  DRAG TO TURN", bpx, FAINT, None);
    }
    launch
}

/// A target's window: its slice turning, and all the survey knows.
#[allow(clippy::too_many_arguments)]
fn window(painter: &egui::Painter, ui: &mut egui::Ui, r: Rect, size: f32, c: &Campaign, art: &mut HomeArt, o: &dft_sim::targets::Offer, lvl: u32, bpx: f32, now: f64) {
    let t = &o.target;
    let s = &o.survey;
    painter.rect_filled(r, 0.0, Color32::from_rgb(12, 12, 14));
    painter.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), bpx)), 0.0, grade_colour(&t.grade));
    let pad = 8.0 * bpx;
    let mut y = r.min.y + pad;
    crate::blockfont::text(painter, pos2(r.min.x + pad, y), egui::Align2::LEFT_TOP, &t.name, bpx * 1.8, INK, Some(SHADOW));
    crate::blockfont::text(painter, pos2(r.max.x - pad, y - bpx), egui::Align2::RIGHT_TOP, &t.grade, bpx * 2.8, grade_colour(&t.grade), Some(SHADOW));
    y += 16.0 * bpx;
    let blurb = c.spec().kind.iter().find(|k| k.name == t.kind).map(|k| k.blurb.to_uppercase()).unwrap_or_default();
    // The kind and its blurb, wrapped to two lines at most.
    let mut lines = vec![t.kind.to_uppercase()];
    let mut cur = String::new();
    for word in blurb.split_whitespace() {
        let next = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if crate::blockfont::measure(&next, bpx * 0.8).x > r.width() - 2.0 * pad && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur = word.to_string();
        } else {
            cur = next;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    for (i, l) in lines.iter().take(3).enumerate() {
        crate::blockfont::text(painter, pos2(r.min.x + pad, y), egui::Align2::LEFT_TOP, l, bpx * 0.8, if i == 0 { INK } else { DIM }, None);
        y += 7.5 * bpx;
    }
    y += 2.0 * bpx;
    // The body itself, turning: its surface map (from the generator) on a tilted sphere inside
    // the outline of its slice, lit in steps, on a screen grid of whole cells.
    let key = format!("{}-{}", t.name, lvl);
    if !art.map.asked.contains(&key) {
        art.map.asked.insert(key.clone());
        let (planet, slot, k2, sd) = (o.planet.clone(), art.map.maps.clone(), key.clone(), t.seed);
        std::thread::spawn(move || {
            let m = surface_map(&planet, lvl, sd);
            slot.lock().unwrap().insert(k2, Arc::new(m));
        });
    }
    let map = art.map.maps.lock().unwrap().get(&key).cloned();
    let cellpx = (bpx * 0.5).round().max(2.0);
    let dcells = ((size * 0.92 / cellpx) as usize).max(16);
    let centre = pos2((r.center().x).round(), (y + size / 2.0).round());
    let half = dcells as f32 * cellpx / 2.0;
    let rr = Rect::from_center_size(centre, vec2(half * 2.0, half * 2.0));
    let rr = Rect::from_min_size(pos2(rr.min.x.round(), rr.min.y.round()), rr.size());
    if let Some(map) = map {
        let planet = &o.planet;
        let spin = now * 0.35;
        let tilt: f64 = 0.4;
        let light = {
            let l = [-0.55f64, 0.5, 0.67];
            let n = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
            [l[0] / n, l[1] / n, l[2] / n]
        };
        let mut px = vec![0u8; dcells * dcells * 4];
        let hc = dcells as f64 / 2.0;
        for j in 0..dcells {
            for i in 0..dcells {
                let (vx, vy) = ((i as f64 + 0.5 - hc) / hc, -((j as f64 + 0.5 - hc) / hc));
                // The body's own outline (its slice's surface, by direction).
                let phi = vy.atan2(vx);
                let edge = (planet.surface_radius(phi.cos(), phi.sin()) / planet.max_radius).clamp(0.3, 1.0);
                let q = (vx * vx + vy * vy).sqrt() / edge;
                if q >= 1.0 {
                    continue;
                }
                let (nx, ny) = (vx / edge, vy / edge);
                let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
                // To the body's frame: its pole up, tipped toward us, turning about its pole.
                let (bx, by0, bz0) = (nx, nz, ny);
                let (by, bz) = (by0 * tilt.cos() - bz0 * tilt.sin(), by0 * tilt.sin() + bz0 * tilt.cos());
                let lon = (by.atan2(bx) + spin).rem_euclid(std::f64::consts::TAU);
                let lat = bz.clamp(-1.0, 1.0).asin();
                let ti = ((lon / std::f64::consts::TAU) * MAP_W as f64) as usize % MAP_W;
                let tj = (((std::f64::consts::FRAC_PI_2 - lat) / std::f64::consts::PI) * MAP_H as f64).min(MAP_H as f64 - 1.0) as usize;
                let c = map[tj * MAP_W + ti];
                // Light in four steps, the limb a step down.
                let l = nx * light[0] + ny * light[1] + nz * light[2];
                let mut k = if l > 0.55 { 1.0 } else if l > 0.2 { 0.8 } else if l > -0.05 { 0.55 } else { 0.22 };
                if q > 0.93 {
                    k *= 0.75;
                }
                let o = (j * dcells + i) * 4;
                px[o..o + 4].copy_from_slice(&[(c[0] as f64 * k) as u8, (c[1] as f64 * k) as u8, (c[2] as f64 * k) as u8, 255]);
            }
        }
        // The survey's scan: a one-cell ION 3 column sweeping across every 6 s, over the body.
        let col_i = (((now / 6.0).fract()) * dcells as f64) as usize;
        let ion3 = crate::energy_art::ION.0[3];
        for j in 0..dcells {
            let o = (j * dcells + col_i) * 4;
            if px[o + 3] > 0 {
                px[o..o + 4].copy_from_slice(&[(ion3[0] * 255.0) as u8, (ion3[1] * 255.0) as u8, (ion3[2] * 255.0) as u8, 255]);
            }
        }
        let tkey = format!("{key}-{dcells}");
        let img = egui::ColorImage::from_rgba_unmultiplied([dcells, dcells], &px);
        match art.map.turned.get_mut(&tkey) {
            Some(tx) => tx.set(img, egui::TextureOptions::NEAREST),
            None => {
                art.map.turned.insert(tkey.clone(), ui.ctx().load_texture(tkey.clone(), img, egui::TextureOptions::NEAREST));
            }
        }
        if let Some(tex) = art.map.turned.get(&tkey) {
            painter.image(tex.id(), rr, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
    } else {
        crate::blockfont::text(painter, centre, egui::Align2::CENTER_CENTER, "SURVEYING", bpx, FAINT, None);
    }
    y += size + 6.0 * bpx;
    let row = |y: f32, k: &str, v: &str| {
        crate::blockfont::text(painter, pos2(r.min.x + pad, y), egui::Align2::LEFT_TOP, k, bpx, DIM, None);
        crate::blockfont::text(painter, pos2(r.min.x + pad + 44.0 * bpx, y), egui::Align2::LEFT_TOP, v, bpx, INK, None);
    };
    let days = c.master.trip_days(c.spec(), t.ly);
    let trip = if days > 730.0 { format!("{:.1} LY   {:.0} YEARS", t.ly, days / 365.25) } else { format!("{:.1} LY   {:.0} DAYS", t.ly, days) };
    row(y, "DISTANCE", &trip);
    y += 10.0 * bpx;
    row(y, "ACROSS", &format!("{:.0} M", t.radius_m * 2.0));
    y += 10.0 * bpx;
    let core = match (&s.core, s.purity) {
        (Some(k), Some(p)) => format!("{}  {:.0}% PURE", k.to_uppercase(), p * 100.0),
        (Some(k), None) => k.to_uppercase(),
        _ => "?".into(),
    };
    row(y, "CORE", &core);
    y += 10.0 * bpx;
    row(y, "TO CORE", &format!("{}-{} MIN", mins(t.eta_s.0), mins(t.eta_s.2)));
    y += 12.0 * bpx;
    // The elements, a line each with a bar by share.
    let most = s.elements.iter().map(|e| e.share).fold(1e-9, f64::max);
    for e in &s.elements {
        if y > r.max.y - 10.0 * bpx {
            break;
        }
        let bw = ((e.share / most) as f32 * (r.width() * 0.4)).max(bpx);
        painter.rect_filled(Rect::from_min_size(pos2(r.min.x + pad, y + bpx), vec2(bw, 6.0 * bpx)), 0.0, if e.sure { c32(crate::parts::TEMPER[0]) } else { Color32::from_rgb(60, 54, 40) });
        crate::blockfont::text(painter, pos2(r.min.x + pad + r.width() * 0.42, y), egui::Align2::LEFT_TOP, &format!("{}{}  {:.2}%", e.symbol.to_uppercase(), if e.sure { "" } else { "?" }, e.share * 100.0), bpx, INK, None);
        y += 9.0 * bpx;
    }
    let _ = Pos2::ZERO;
}
