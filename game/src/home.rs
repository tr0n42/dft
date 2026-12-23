//! The home base: the master swarm's city (Benjamin, 23 Dec 2026: "it's a glorified menu pretty
//! much, but it should reflect a growing machine megacity"). Drawn to the art director's "Section"
//! (docs/art-direction/2026-12-23-home-base/direction.md, H2-H10): a cross-section of a home rock
//! with the city packed on it and dug into it, the master swarm's band overhead, and five works,
//! each a silhouette of its own and a gauge of its page:
//! - the Forge (meta upgrades): a converter egg on trunnions, embers when nothing can be bought, a
//!   white-yellow mouth and sparks when something can; it pours into the rock;
//! - the Hoard (materials): a bunker cut in the rock, one stratum per run in the colours of what
//!   came home;
//! - the Archive (statistics): a column hanging from the band, one drum per expedition, banded in
//!   that body's materials;
//! - the Wheel (permanent upgrades, the lottery, still to come): a trommel, still, hatch shut;
//! - the Survey array (the next target): listening bowls on the highest ridge, one per survey level.
//! Everything else is lesser works rising from the rock and hanging from the band, joined by
//! filaments, more of them as the city's mass grows. The layout comes from the playthrough's seed
//! and only ever adds (the art critic, 23 Dec: "Growth must add to the city, never re-roll it").
//! The ground is the home rock's own cells (dft-sim render.rs), the sky the home sky.
//!
//! (A raster, not a world scene: the director's H1 wants the world renderer; that is for Benjamin
//! to decide, docs/critiques/2026-12-23-home-base/response.md.)
use crate::campaign::{Campaign, Page};
use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, Rect, pos2, vec2};
use dft_sim::noise::{hash, unit};

pub struct HomePlugin;

impl Plugin for HomePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HomeArt>();
    }
}

/// The city's picture in blocks.
pub const CW: usize = 480;
pub const CH: usize = 270;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Forge,
    Hoard,
    Archive,
    Wheel,
    Survey,
}

impl Work {
    pub fn page(self) -> Page {
        match self {
            Work::Forge => Page::Forge,
            Work::Hoard => Page::Hoard,
            Work::Archive => Page::Archive,
            Work::Wheel => Page::Wheel,
            Work::Survey => Page::Survey,
        }
    }
}

/// What the home screens keep between frames: textures, the city's picture and what it was drawn
/// from, the trip's picture.
#[derive(Resource, Default)]
pub struct HomeArt {
    pub trip_px: Vec<u8>,
    pub trip_tex: Option<egui::TextureHandle>,
    city_px: Vec<u8>,
    city_tex: Option<egui::TextureHandle>,
    reveal_tex: Option<egui::TextureHandle>,
    /// What the city was last drawn from (a key), and where its works are (blocks).
    city_key: u64,
    pub works: Vec<(Work, [i32; 4])>,
    pub hover: Option<Work>,
    mats: Option<dft_sim::materials::MaterialTable>,
    rock: Option<(u64, Vec<u8>)>,
    /// The target's body (RGBA, square) for the trip out's end, and its texture.
    pub arrival: Option<(usize, Vec<u8>)>,
    arrival_tex: Option<egui::TextureHandle>,
    /// Page textures (thumbnails, by key).
    pub thumbs: std::collections::HashMap<String, egui::TextureHandle>,
}

impl HomeArt {
    pub fn mats(&mut self) -> &dft_sim::materials::MaterialTable {
        if self.mats.is_none() {
            self.mats = dft_sim::materials::MaterialTable::load(&crate::data_dir().join("materials.toml").to_string_lossy()).ok();
        }
        self.mats.as_ref().expect("materials.toml")
    }

    /// A material's colour, by name.
    pub fn colour(&mut self, name: &str) -> [u8; 3] {
        let m = self.mats();
        m.id(name).map(|i| m.get(i).colour).unwrap_or([110, 100, 90])
    }
}

fn h(seed: u64, a: i64, b: i64, k: u64) -> f64 {
    unit(hash(seed, a, b, k))
}

fn lum(c: [u8; 3]) -> f64 {
    0.2126 * c[0] as f64 + 0.7152 * c[1] as f64 + 0.0722 * c[2] as f64
}

fn scale(c: [u8; 3], k: f64) -> [u8; 3] {
    [(c[0] as f64 * k).min(255.0) as u8, (c[1] as f64 * k).min(255.0) as u8, (c[2] as f64 * k).min(255.0) as u8]
}

fn f8(c: [f32; 3]) -> [u8; 3] {
    [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8]
}

/// A colour brought to a luminance.
fn to_lum(c: [u8; 3], l: f64) -> [u8; 3] {
    let now = lum(c).max(1.0);
    scale(c, l / now)
}

struct Canvas {
    px: Vec<[u8; 4]>,
    /// Which work owns each block (for hover lighting).
    owner: Vec<u8>,
}

impl Canvas {
    fn set(&mut self, x: i32, y: i32, c: [u8; 3], owner: u8) {
        if x < 0 || y < 0 || x >= CW as i32 || y >= CH as i32 {
            return;
        }
        let i = y as usize * CW + x as usize;
        self.px[i] = [c[0], c[1], c[2], 255];
        self.owner[i] = owner;
    }
    fn get(&self, x: i32, y: i32) -> Option<[u8; 4]> {
        if x < 0 || y < 0 || x >= CW as i32 || y >= CH as i32 {
            return None;
        }
        Some(self.px[y as usize * CW + x as usize])
    }
}

/// The ground's surface height (block row) at column x: 62-72% down, the highest ridge on the right.
pub fn ground_y(seed: u64, x: i32) -> i32 {
    let xf = x as f64;
    let w = (xf / 37.0 + h(seed, 1, 0, 3) * 6.0).sin() * 2.5 + (xf / 13.0 + h(seed, 2, 0, 3) * 6.0).sin() * 1.2;
    let ridge = if x > 370 { ((x - 370) as f64 * 0.3).min(22.0) } else { 0.0 };
    (CH as f64 * 0.67 + w - ridge).round() as i32
}

/// The book's state the picture depends on (a change redraws it).
fn city_key(c: &Campaign, affordable: bool, hover: Option<Work>) -> u64 {
    let m = &c.master;
    let mut k = m.seed ^ (m.run.len() as u64) << 40;
    k ^= (m.city_kg() / 1e7).round() as u64;
    k ^= (m.level("survey") as u64) << 20 ^ (m.level("breadth") as u64) << 24 ^ (affordable as u64) << 30;
    k ^= hover.map_or(0, |w| w as u64 + 1) << 34;
    k
}

/// Whether anything at the Forge can be bought.
pub fn affordable(c: &Campaign) -> usize {
    let spec = c.spec();
    spec.upgrade.iter().filter(|u| c.master.cost(spec, &u.key).is_some_and(|(kg, cores)| kg <= c.master.mass_kg() && cores <= c.master.core_value)).count()
}

const OWN_NONE: u8 = 0;

fn own(w: Work) -> u8 {
    w as u8 + 1
}

/// The home rock's cells (RGB, CW wide), from the playthrough's own home body.
fn rock_cells(art: &mut HomeArt, c: &Campaign) -> Vec<u8> {
    let seed = c.master.seed;
    if let Some((s, px)) = &art.rock
        && *s == seed
    {
        return px.clone();
    }
    let spec = c.spec.clone().unwrap();
    let t = dft_sim::master::Target { name: "HOME".into(), kind: spec.kind.first().map(|k| k.name.clone()).unwrap_or_default(), seed: seed % 1_000_000 + 7, radius_m: 1400.0, core_tier: 0, core_radius_m: 50.0, ly: 0.0, eta_s: (0.0, 0.0, 0.0), grade: String::new() };
    let mats = art.mats().clone();
    let px = match dft_sim::targets::build(&spec, &mats, &t) {
        Ok(p) => dft_sim::render::region(&p, -(CW as i64) / 2, (p.max_radius * 0.75) as i64, CW as u32, CH as u32, 1),
        Err(_) => vec![60; CW * CH * 3],
    };
    art.rock = Some((seed, px.clone()));
    px
}

/// The city's picture (RGBA, CW x CH), its works' boxes, over the home sky.
fn render_city(art: &mut HomeArt, c: &Campaign, sky: Option<&[u8]>, hover: Option<Work>, can_buy: bool) -> (Vec<u8>, Vec<(Work, [i32; 4])>) {
    let seed = c.master.seed;
    let m = &c.master;
    let mut cv = Canvas { px: vec![[0, 0, 0, 255]; CW * CH], owner: vec![OWN_NONE; CW * CH] };
    // The sky: the home panorama around where the view first looks, darkened to the 6-12 band.
    if let Some(sky) = sky {
        let (ax, ay) = crate::galaxy::view_start(crate::galaxy::HOME_GALAXY, seed);
        let (w, hh) = (crate::galaxy::W as i64, crate::galaxy::H as i64);
        for y in 0..CH {
            for x in 0..CW {
                let i = ((ax as i64 - CW as i64 / 2 + x as i64).rem_euclid(w)) as usize;
                let j = ((ay as i64 - CH as i64 / 2 + y as i64).clamp(0, hh - 1)) as usize;
                let k = (j * crate::galaxy::W + i) * 4;
                // (Darkened: the sky keeps to the 6-12 band, its stars a little over, H4.)
                let c = scale([sky[k], sky[k + 1], sky[k + 2]], 0.42);
                cv.px[y * CW + x] = [c[0], c[1], c[2], 255];
            }
        }
    }
    // The rock: the home body's own cells, darkened (30 or less), a lit lip on top.
    let rock = rock_cells(art, c);
    // (Darkened as a whole, so the rock keeps its own grain and colours: its middle at about 22,
    // nothing over 32; the top block lit, 48.)
    let mean = (0..CW * CH).map(|i| lum([rock[i * 3], rock[i * 3 + 1], rock[i * 3 + 2]])).sum::<f64>() / (CW * CH) as f64;
    let kr = 22.0 / mean.max(1.0);
    for x in 0..CW as i32 {
        let g = ground_y(seed, x);
        for y in g.max(0)..CH as i32 {
            let k = (y as usize * CW + x as usize) * 3;
            let rc = scale([rock[k], rock[k + 1], rock[k + 2]], kr);
            let rc = if y == g { to_lum(rc, 48.0) } else if y == g + 1 { to_lum(rc, 36.0) } else if lum(rc) > 32.0 { to_lum(rc, 32.0) } else { rc };
            cv.set(x, y, rc, OWN_NONE);
        }
    }
    let mut works: Vec<(Work, [i32; 4])> = Vec::new();
    // The band: the master swarm, thick by its mass (4-22% of the height).
    let kg = m.city_kg().max(1.0);
    let frac = 0.04 + 0.18 * ((kg.log10() - 8.5) / 3.5).clamp(0.0, 1.0);
    let th = (CH as f64 * frac).round() as i32;
    let yb = (CH as f64 * 0.16).round() as i32;
    let mut band_bottom = vec![0i32; CW];
    for x in 0..CW as i32 {
        let wob = ((x as f64 / 41.0 + h(seed, 3, 0, 9) * 6.0).sin() * 3.0 + (x as f64 / 17.0).sin() * 1.5) as i32;
        let top = yb - th / 2 + wob + (h(seed, x as i64, 0, 11) * 2.0) as i32;
        let bot = yb + th / 2 + wob + (h(seed, x as i64, 1, 11) * 3.0) as i32;
        band_bottom[x as usize] = bot;
        for y in top..=bot {
            let edge = (y - top).min(bot - y);
            let r = h(seed, x as i64, y as i64, 13);
            if edge < 2 && r < 0.45 {
                continue;
            }
            let base = if r < 0.5 { [34, 36, 44] } else if r < 0.85 { [46, 44, 48] } else { [58, 48, 40] };
            let glint = h(seed, x as i64, y as i64, 17);
            let col = if glint < 0.018 { [70, 150, 132] } else if glint < 0.026 { [140, 110, 60] } else { base };
            cv.set(x, y, col, OWN_NONE);
        }
    }
    // The five works' places.
    let g = |x: i32| ground_y(seed, x);
    // Forge: a converter egg, mouth up, on trunnions, the city's middle.
    let (fx, fw, fh) = (250, 34, 54);
    let fg = g(fx);
    let fy0 = fg - fh - 6;
    works.push((Work::Forge, [fx - fw / 2 - 6, fy0 - 4, fx + fw / 2 + 6, fg]));
    // Hoard: a bunker in the rock, left of the forge.
    let hold = m.mass_kg().max(1.0);
    let hh_blocks = (14.0 + 10.0 * (hold / 1e8).max(1.0).log10()).min((CH as i32 - g(165) - 12) as f64) as i32;
    let (hx0, hx1) = (118, 214);
    let hy0 = g(165) + 7;
    works.push((Work::Hoard, [hx0, hy0, hx1, hy0 + hh_blocks]));
    // Archive: a column hanging from the band.
    let ax = 338;
    let drums = m.run.len().max(1) as i32;
    works.push((Work::Archive, [ax - 7, band_bottom[ax as usize], ax + 7 + if drums > 12 { 16 } else { 0 }, (band_bottom[ax as usize] + drums.min(12) * 11 + 4).min(g(ax))]));
    // Wheel: a trommel near the ground, left.
    let wx0 = 30;
    let wy = g(70) - 16;
    works.push((Work::Wheel, [wx0 - 2, wy - 12, wx0 + 72, g(70)]));
    // Survey array: bowls on the highest ridge.
    let bowls = (m.level("survey") + 1).min(6) as i32;
    works.push((Work::Survey, [392, g(470) - 30, CW as i32 - 2, g(400) + 1]));
    // Lesser works: from a fixed sequence of places, more as the city grows; never where a work is.
    let n = (16.0 + 12.0 * (kg / 1e8).max(1.0).log10() + m.run.len() as f64 * 3.0).min(140.0) as i64;
    let clear = |x0: i32, y0: i32, x1: i32, y1: i32| works.iter().all(|(_, r)| x1 < r[0] - 3 || x0 > r[2] + 3 || y1 < r[1] - 3 || y0 > r[3] + 3);
    let windows = [crate::energy_art::FIRE.0[2], crate::energy_art::ION.0[2], [0.43, 0.67, 0.57], crate::energy_art::PLASMA.0[3], crate::energy_art::FIRE.0[3]];
    let mats_pairs: [(&[[f32; 3]], &[[f32; 3]]); 4] = [(&crate::parts::RUST, &crate::parts::STEEL), (&crate::parts::STEEL, &crate::parts::BRASS), (&crate::parts::PRIMER, &crate::parts::OIL), (&crate::parts::BRASS, &crate::parts::VERDI)];
    let mut placed = 0;
    // (The skyline so far: ground works are built on what is there, so the city stacks up.)
    let mut skyline: Vec<i32> = (0..CW as i32).map(&g).collect();
    for k in 0..1200i64 {
        if placed >= n {
            break;
        }
        let hang = h(seed, k, 0, 21) < 0.35;
        let w = 6 + (h(seed, k, 1, 21) * 9.0) as i32;
        let hgt = if hang { 5 + (h(seed, k, 2, 21) * 14.0) as i32 } else { 7 + (h(seed, k, 2, 21) * 22.0) as i32 };
        let x0 = 4 + (h(seed, k, 3, 21) * (CW as f64 - 8.0 - w as f64)) as i32;
        let (y0, y1) = if hang {
            let b = band_bottom[(x0 + w / 2) as usize];
            (b - 1, b - 1 + hgt)
        } else {
            let gy = (x0..x0 + w).map(|x| skyline[x as usize]).min().unwrap_or(0);
            (gy - hgt, gy + 1)
        };
        // (Not up into the band's reach: the city keeps under 55% of the way up to it.)
        let ground_here = g(x0 + w / 2);
        if !hang && ground_here - y0 > ((ground_here - band_bottom[(x0 + w / 2) as usize]) as f64 * 0.55) as i32 {
            continue;
        }
        if !clear(x0, y0, x0 + w, y1) {
            continue;
        }
        if !hang {
            for x in x0..x0 + w {
                skyline[x as usize] = skyline[x as usize].min(y0);
            }
        }
        placed += 1;
        let (body, trim) = mats_pairs[(h(seed, k, 4, 21) * 4.0) as usize % 4];
        let win = windows[(h(seed, k, 5, 21) * windows.len() as f64) as usize % windows.len()];
        for y in y0..y1 {
            for x in x0..x0 + w {
                // Stepped, rounded: corners cut, the top stepped.
                let fy = if hang { y1 - 1 - y } else { y - y0 };
                let edge = (x - x0).min(x0 + w - 1 - x);
                if fy < 2 && edge < 2 - fy {
                    continue;
                }
                let step = (h(seed, k, (x - x0) as i64 / 3, 23) * 3.0) as i32;
                if fy < step {
                    continue;
                }
                let r = h(seed, x as i64, y as i64, 29);
                let mut col = if r < 0.7 { body[((r * 10.0) as usize).min(body.len() - 1)] } else { trim[((r * 7.0) as usize) % trim.len()] };
                if fy == step {
                    col = body[0];
                }
                let mut c8 = f8(col);
                let foot = if hang { fy } else { y1 - 1 - y };
                if !hang && foot < 3 {
                    c8 = scale(c8, 0.6);
                }
                cv.set(x, y, to_lum(c8, lum(c8).clamp(45.0, 90.0)), OWN_NONE);
            }
        }
        // One process window.
        let (wx, wy) = (x0 + w / 2 - 1, (y0 + y1) / 2);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            cv.set(wx + dx, wy + dy, f8(win), OWN_NONE);
        }
        // A filament to the band from a ground work.
        if !hang && h(seed, k, 6, 21) < 0.6 {
            let (sx, sy) = (x0 + w / 2, y0);
            let ex = (sx + ((h(seed, k, 7, 21) - 0.5) * 50.0) as i32).clamp(0, CW as i32 - 1);
            let ey = band_bottom[ex as usize];
            let steps = ((sy - ey).abs() + (ex - sx).abs()).max(1);
            for s in 0..=steps {
                let u = s as f64 / steps as f64;
                let sag = (u * (1.0 - u)) * 4.0 * 8.0;
                let x = sx as f64 + (ex - sx) as f64 * u + sag * 0.6;
                let y = sy as f64 + (ey - sy) as f64 * u;
                if cv.get(x as i32, y as i32).is_some_and(|p| lum([p[0], p[1], p[2]]) < 40.0) {
                    cv.set(x as i32, y as i32, [36, 34, 38], OWN_NONE);
                }
            }
        }
    }
    // --- The Forge.
    let fire = crate::energy_art::FIRE.0;
    let fc = fy0 + fh / 2;
    for y in fy0..fy0 + fh {
        for x in fx - fw / 2..=fx + fw / 2 {
            // An egg, narrower at the mouth (top).
            let v = (y - fc) as f64 / (fh as f64 / 2.0);
            let half = fw as f64 / 2.0 * (1.0 - v * v).max(0.0).sqrt() * (1.0 - 0.28 * (-v).max(0.0));
            let dx = (x - fx) as f64;
            if dx.abs() > half {
                continue;
            }
            let r = h(seed, x as i64 / 3, y as i64 / 3, 31);
            let pal = if r < 0.5 { crate::parts::RUST.as_slice() } else if r < 0.8 { crate::parts::STEEL.as_slice() } else { crate::parts::PRIMER.as_slice() };
            let shade = ((dx / half.max(1.0)) * 0.5 + 0.5) * (pal.len() - 1) as f64;
            let mut c8 = f8(pal[(shade as usize).min(pal.len() - 1)]);
            // The mouth's glow on the lip and the metal round it.
            let near = ((y - fy0) as f64 / 8.0).min(1.0);
            if can_buy && near < 1.0 {
                c8 = f8(fire[(2.0 + near * 2.0) as usize]);
            }
            if (y - fy0) % 11 == 6 && dx.abs() < half - 1.0 {
                c8 = scale(c8, 0.7);
            }
            cv.set(x, y, to_lum(c8, lum(c8).clamp(45.0, if can_buy { 200.0 } else { 90.0 })), own(Work::Forge));
        }
    }
    // Its mouth: white-yellow when something can be bought, embers when not.
    let mouth = if can_buy { [fire[0], fire[1], fire[1], fire[2]] } else { [fire[4], fire[5], fire[4], fire[5]] };
    for y in fy0 - 2..fy0 + 6 {
        for x in fx - 6..=fx + 6 {
            let k = ((x - fx).abs() + (y - fy0 + 2)) as usize / 3;
            cv.set(x, y, f8(mouth[k.min(3)]), own(Work::Forge));
        }
    }
    // Trunnions and the frame down to the rock.
    for side in [-1, 1] {
        let tx = fx + side * (fw / 2 + 3);
        for y in fc - 2..=fg {
            for dx in 0..3 {
                cv.set(tx + dx * side, y, f8(crate::parts::STEEL[2]), own(Work::Forge));
            }
        }
        for dx in -3..=3 {
            for dy in -3..=3 {
                if dx * dx + dy * dy <= 9 {
                    cv.set(tx + dx, fc + dy, f8(crate::parts::BRASS[1]), own(Work::Forge));
                }
            }
        }
    }
    // It pours into the rock.
    for y in fy0 + fh..fg + 9 {
        cv.set(fx, y, f8(fire[if can_buy { 1 } else { 4 }]), own(Work::Forge));
    }
    // --- The Hoard: a bunker; strata, one a run, in what came home.
    for y in hy0 - 2..hy0 + hh_blocks + 2 {
        for x in hx0 - 2..=hx1 + 2 {
            let wall = x < hx0 || x > hx1 || y < hy0 || y >= hy0 + hh_blocks;
            cv.set(x, y, if wall { f8(crate::parts::STEEL[2]) } else { [7, 7, 9] }, own(Work::Hoard));
        }
    }
    let fill = (hh_blocks as f64 * 0.8) as i32;
    let total: f64 = m.run.iter().map(|r| r.home_kg).sum::<f64>().max(1.0);
    let mut y = hy0 + hh_blocks;
    let runs: Vec<_> = m.run.clone();
    for (ri, r) in runs.iter().enumerate() {
        let t = ((r.home_kg / total) * fill as f64).round().max(2.0) as i32;
        let mut mix: Vec<(String, f64)> = r.report.materials.iter().map(|(k, v)| (k.clone(), *v)).collect();
        mix.sort_by(|a, b| b.1.total_cmp(&a.1));
        mix.truncate(4);
        let msum: f64 = mix.iter().map(|x| x.1).sum::<f64>().max(1.0);
        let cols: Vec<([u8; 3], f64)> = mix.iter().map(|(n, v)| (art.colour(n), v / msum)).collect();
        for yy in (y - t).max(hy0 + 1)..y {
            for x in hx0..=hx1 {
                let u = h(seed, x as i64, yy as i64 + ri as i64 * 1000, 37);
                let mut acc = 0.0;
                let mut col = cols.first().map_or([90, 80, 70], |c| c.0);
                for (cc, f) in &cols {
                    acc += f;
                    if u < acc {
                        col = *cc;
                        break;
                    }
                }
                let lip = yy == y - t;
                let grain = 0.82 + 0.36 * h(seed, x as i64, yy as i64, 41);
                let c8 = scale(col, grain * if lip { 1.15 } else { 1.0 });
                cv.set(x, yy, to_lum(c8, lum(c8).clamp(30.0, 85.0)), own(Work::Hoard));
            }
        }
        y -= t;
    }
    // A shaft from the surface down to it.
    for yy in g(150)..hy0 - 2 {
        for x in 148..=152 {
            cv.set(x, yy, if x == 148 || x == 152 { f8(crate::parts::STEEL[2]) } else { [8, 8, 10] }, own(Work::Hoard));
        }
    }
    // --- The Archive: drums hanging from the band.
    for (ri, r) in runs.iter().enumerate() {
        let col = ri as i32 / 12;
        let k = ri as i32 % 12;
        let cx = ax + col * 16;
        let top = band_bottom[cx as usize] + k * 11;
        let mut mix: Vec<(String, f64)> = r.report.materials.iter().map(|(k, v)| (k.clone(), *v)).collect();
        mix.sort_by(|a, b| b.1.total_cmp(&a.1));
        for dy in 0..11 {
            for dx in -6i32..=6 {
                let ring = dy == 0 || dy == 10;
                let c8 = if ring {
                    f8(crate::parts::STEEL[1])
                } else if dx.abs() == 6 {
                    f8(crate::parts::STEEL[2])
                } else {
                    let band = ((dy - 1) as usize * mix.len().max(1)) / 9;
                    let name = mix.get(band.min(mix.len().saturating_sub(1))).map(|x| x.0.clone()).unwrap_or_default();
                    let cc = art.colour(&name);
                    scale(cc, 0.85 + 0.3 * h(seed, dx as i64, (dy + ri as i32 * 20) as i64, 43))
                };
                cv.set(cx + dx, top + dy, to_lum(c8, lum(c8).clamp(45.0, 90.0)), own(Work::Archive));
            }
        }
    }
    if runs.is_empty() {
        for dy in 0..6 {
            cv.set(ax, band_bottom[ax as usize] + dy, f8(crate::parts::STEEL[2]), own(Work::Archive));
        }
    }
    // --- The Wheel: a trommel, tilted 1:10, round end rings, perforated, still, hatch shut.
    let len = 66;
    for s in 0..len {
        let x = wx0 + s;
        let yc = wy + s / 10 - 3;
        for dy in -9i32..=9 {
            let ring = s < 3 || s >= len - 3;
            if !ring && dy.abs() > 7 {
                continue;
            }
            // (A drum: lit along its upper middle, dark at its rims.)
            let r = ((dy as f64 + 2.0) / 9.0).abs();
            let mut c8 = if ring { f8(crate::parts::BRASS[((r * 2.5) as usize).min(3)]) } else { f8(crate::parts::STEEL[((r * 2.4) as usize).min(2)]) };
            if !ring && dy.abs() == 7 {
                c8 = f8(crate::parts::OIL[0]);
            }
            if !ring && s % 6 == 3 && dy.rem_euclid(6) == 2 && dy.abs() < 7 {
                c8 = [12, 12, 14];
            }
            if ring && (dy == -9 || dy == 9) {
                c8 = f8(crate::parts::VERDI[1]);
            }
            cv.set(x, yc + dy, to_lum(c8, lum(c8).clamp(45.0, 90.0)), own(Work::Wheel));
        }
    }
    // Its hatch, shut, and one amber lamp.
    for dx in 0..8 {
        cv.set(wx0 + 30 + dx, wy - 9, f8(crate::parts::OIL[0]), own(Work::Wheel));
    }
    cv.set(wx0 + 34, wy - 11, f8(crate::parts::BRASS[0]), own(Work::Wheel));
    cv.set(wx0 + 35, wy - 11, f8(crate::parts::BRASS[0]), own(Work::Wheel));
    for sx in [wx0 + 10, wx0 + 54] {
        for y in wy + (sx - wx0) / 10 + 6..=g(sx) {
            cv.set(sx, y, f8(crate::parts::STEEL[2]), own(Work::Wheel));
            cv.set(sx + 1, y, f8(crate::parts::STEEL[2]), own(Work::Wheel));
        }
    }
    // --- The Survey array: listening bowls on the ridge, facing up and out.
    let br = 12 + m.level("breadth") as i32 * 2;
    for b in 0..bowls {
        let gap = (2 * br + 3).min((CW as i32 - 400) / bowls.max(1));
        let bx = (442 - (bowls - 1) * gap / 2 + b * gap).clamp(396 + br, CW as i32 - br - 2);
        let base = g(bx);
        let (cx, cy) = (bx, base - br - 2);
        for dy in -br..=br {
            for dx in -br..=br {
                let d = ((dx * dx + dy * dy) as f64).sqrt();
                // A bowl: a thick half ring open to the upper side, tilted out.
                let a = (dy as f64).atan2(dx as f64 + 0.3 * br as f64 * if b % 2 == 0 { 1.0 } else { -1.0 });
                if d > br as f64 || d < br as f64 - 2.5 || a < -0.2 {
                    continue;
                }
                let k = h(seed, dx as i64, dy as i64 + b as i64 * 50, 47);
                let c8 = [(78.0 + k * 18.0) as u8, (76.0 + k * 16.0) as u8, (72.0 + k * 14.0) as u8];
                cv.set(cx + dx, cy + dy, c8, own(Work::Survey));
            }
        }
        for y in cy + br - 1..=base {
            cv.set(cx, y, [70, 68, 64], own(Work::Survey));
        }
        cv.set(cx, cy - 1, f8(crate::energy_art::ION.0[1]), own(Work::Survey));
    }
    // Hover: the work's blocks step up, the rest dims a step.
    let mut out = vec![0u8; CW * CH * 4];
    for i in 0..CW * CH {
        let p = cv.px[i];
        let k = match hover {
            Some(w) if cv.owner[i] == own(w) => 1.3,
            Some(_) => 0.72,
            None => 1.0,
        };
        let c = scale([p[0], p[1], p[2]], k);
        out[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
    }
    (out, works)
}

fn work_name(w: Work) -> &'static str {
    match w {
        Work::Forge => "FORGE",
        Work::Hoard => "HOARD",
        Work::Archive => "ARCHIVE",
        Work::Wheel => "WHEEL",
        Work::Survey => "SURVEY ARRAY",
    }
}

/// Where the city's picture sits on screen, and its block size.
fn placement(screen: Rect) -> (Rect, f32) {
    let px = (screen.width() / CW as f32).max(screen.height() / CH as f32);
    (Rect::from_center_size(screen.center(), vec2(CW as f32 * px, CH as f32 * px)), px)
}

fn ensure_city(ctx: &egui::Context, c: &Campaign, art: &mut HomeArt) {
    let can = affordable(c) > 0;
    let key = city_key(c, can, art.hover) ^ (c.sky.lock().unwrap().is_some() as u64) << 50;
    if art.city_tex.is_some() && art.city_key == key {
        return;
    }
    let sky = c.sky.lock().unwrap().clone();
    let hover = art.hover;
    let (px, works) = render_city(art, c, sky.as_deref().map(|v| v.as_slice()), hover, can);
    art.city_px = px;
    art.works = works;
    art.city_key = key;
    let img = egui::ColorImage::from_rgba_unmultiplied([CW, CH], &art.city_px);
    match &mut art.city_tex {
        Some(t) => t.set(img, egui::TextureOptions::NEAREST),
        None => art.city_tex = Some(ctx.load_texture("home-city", img, egui::TextureOptions::NEAREST)),
    }
}

/// The idle motion over the picture: couriers between the band and the works, the forge's sparks
/// and smoke (H10).
fn motion(painter: &egui::Painter, c: &Campaign, rect: Rect, px: f32, now: f64, can_buy: bool, dim: bool) {
    let seed = c.master.seed;
    let block = |x: f32, y: f32| Rect::from_min_size(pos2(rect.min.x + x.round() * px, rect.min.y + y.round() * px), vec2(px, px));
    let k = if dim { 0.72 } else { 1.0 };
    let col = |c: [f32; 3]| Color32::from_rgb((c[0] * 255.0 * k) as u8, (c[1] * 255.0 * k) as u8, (c[2] * 255.0 * k) as u8);
    // Couriers: up and down between band and ground, each on its own line and pace.
    let yb = CH as f32 * 0.2;
    for i in 0..14 {
        let x = 20.0 + h(seed, i, 0, 51) as f32 * (CW as f32 - 40.0);
        let gy = ground_y(seed, x as i32) as f32 - 2.0;
        let period = 9.0 + h(seed, i, 1, 51) * 7.0;
        let u = ((now / period + h(seed, i, 2, 51)) % 1.0) as f32;
        let tri = if u < 0.5 { u * 2.0 } else { 2.0 - u * 2.0 };
        let y = yb + (gy - yb) * tri;
        let c8 = if u < 0.5 { [0.45, 0.42, 0.4] } else { [0.55, 0.42, 0.3] };
        painter.rect_filled(block(x + (tri * 6.0).sin() * 2.0, y), 0.0, col(c8));
    }
    // The forge: sparks when something can be bought; smoke always.
    let (fx, fy) = (250.0, ground_y(seed, 250) as f32 - 54.0 - 6.0 - 3.0);
    if can_buy {
        for i in 0..10 {
            let life = 1.1 + h(seed, i, 3, 53) * 0.8;
            let u = ((now / life + h(seed, i, 4, 53)) % 1.0) as f32;
            let vx = (h(seed, i, 5, 53) as f32 - 0.5) * 22.0;
            let x = fx + vx * u;
            let y = fy - 26.0 * u + 30.0 * u * u;
            let step = (u * 4.0) as usize;
            painter.rect_filled(block(x, y), 0.0, col(crate::energy_art::FIRE.0[(1 + step).min(5)]));
        }
    }
    for i in 0..8 {
        let life = 5.0 + h(seed, i, 6, 55) * 3.0;
        let u = ((now / life + h(seed, i, 7, 55)) % 1.0) as f32;
        let x = fx + (h(seed, i, 8, 55) as f32 - 0.5) * 6.0 + u * 10.0;
        let y = fy - 4.0 - u * 40.0;
        let s = 1.0 + (u * 3.0).floor();
        let shade = 0.3 - 0.12 * u;
        painter.rect_filled(Rect::from_min_size(pos2(rect.min.x + x.round() * px, rect.min.y + y.round() * px), vec2(px * s, px * s)), 0.0, col([shade + 0.04, shade + 0.02, shade]));
    }
}

/// The city, its works lit on hover, a click opening a work's page.
pub fn city(ctx: &egui::Context, c: &mut Campaign, art: &mut HomeArt, now: f64) {
    let screen = ctx.content_rect();
    let (rect, px) = placement(screen);
    ensure_city(ctx, c, art);
    let can = affordable(c);
    let mut clicked = None;
    egui::Area::new(egui::Id::new("home-city")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let resp = ui.allocate_rect(screen, egui::Sense::click());
        let painter = ui.painter();
        painter.rect_filled(screen, 0.0, Color32::from_rgb(4, 4, 6));
        if let Some(t) = &art.city_tex {
            painter.image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        motion(painter, c, rect, px, now, can > 0, art.hover.is_some());
        // Which work is under the pointer.
        let mut over = None;
        if let Some(p) = resp.hover_pos() {
            let bx = ((p.x - rect.min.x) / px) as i32;
            let by = ((p.y - rect.min.y) / px) as i32;
            over = art.works.iter().find(|(_, r)| bx >= r[0] && bx <= r[2] && by >= r[1] && by <= r[3]).map(|w| w.0);
        }
        if over != art.hover {
            art.hover = over;
        }
        if resp.clicked()
            && let Some(w) = over
        {
            clicked = Some(w);
        }
        // One line at the bottom left (H8), and the book's state at the top left.
        let bpx = (px * 0.75).round().max(2.0);
        let m = &c.master;
        let (y, d, hr) = m.date();
        let status = format!("MASTER SWARM  {}   CORES {:.0}   {y}.{d:03} {hr:02}H", crate::travel::mass(m.city_kg()), m.core_value);
        crate::blockfont::text(painter, pos2(screen.min.x + 4.0 * bpx, screen.min.y + 4.0 * bpx), egui::Align2::LEFT_TOP, &status, bpx, Color32::from_rgb(170, 164, 150), Some(Color32::from_rgb(10, 10, 12)));
        let line = match over {
            Some(Work::Forge) => format!("FORGE  {can} READY"),
            Some(Work::Hoard) => format!("HOARD  {}", crate::travel::mass(m.mass_kg())),
            Some(Work::Archive) => format!("ARCHIVE  {} EXPEDITIONS", m.run.len()),
            Some(Work::Wheel) => "WHEEL  STILL".to_string(),
            Some(Work::Survey) => "SURVEY ARRAY  NEXT MEAL".to_string(),
            None => String::new(),
        };
        if !line.is_empty() {
            crate::blockfont::text(painter, pos2(screen.min.x + 4.0 * bpx, screen.max.y - 4.0 * bpx), egui::Align2::LEFT_BOTTOM, &line, bpx * 1.5, Color32::from_rgb(214, 206, 188), Some(Color32::from_rgb(10, 10, 12)));
        }
        if let Some(msg) = &c.msg {
            crate::blockfont::text(painter, pos2(screen.center().x, screen.max.y - 4.0 * bpx), egui::Align2::CENTER_BOTTOM, msg, bpx, Color32::from_rgb(220, 140, 90), None);
        }
        if c.sample {
            crate::blockfont::text(painter, pos2(screen.max.x - 4.0 * bpx, screen.min.y + 4.0 * bpx), egui::Align2::RIGHT_TOP, "SAMPLE BOOK", bpx, Color32::from_rgb(220, 140, 90), None);
        }
        let _ = work_name;
    });
    if let Some(w) = clicked {
        c.page = w.page();
        art.hover = None;
    }
}

/// The city coming in block by block over the trip's end (u: 0 none .. 1 all).
pub fn city_reveal(ctx: &egui::Context, c: &mut Campaign, art: &mut HomeArt, _now: f64, u: f64) {
    art.hover = None;
    ensure_city(ctx, c, art);
    let mut px = art.city_px.clone();
    for y in 0..CH {
        for x in 0..CW {
            // (The trip's own reveal order, at the trip's block size.)
            let tx = x * crate::travel::BW / CW;
            let ty = y * crate::travel::BH / CH;
            if crate::travel::reveal_order(tx, ty, 2) >= u {
                px[(y * CW + x) * 4 + 3] = 0;
            }
        }
    }
    let img = egui::ColorImage::from_rgba_unmultiplied([CW, CH], &px);
    match &mut art.reveal_tex {
        Some(t) => t.set(img, egui::TextureOptions::NEAREST),
        None => art.reveal_tex = Some(ctx.load_texture("home-reveal", img, egui::TextureOptions::NEAREST)),
    }
    let screen = ctx.content_rect();
    let (rect, _) = placement(screen);
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("campaign-trip")));
    if let Some(t) = &art.reveal_tex {
        painter.image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
}

/// The trip out's end: the target's body ahead, growing out of the knot.
pub fn target_arrival(painter: &egui::Painter, _c: &Campaign, art: &mut HomeArt, rect: Rect, px: f32, el: f64, dur: f64) {
    let Some((n, rgba)) = &art.arrival else { return };
    let u = ((el - (dur - 2.6)) / 2.6).clamp(0.0, 1.0) as f32;
    if u <= 0.0 {
        return;
    }
    if art.arrival_tex.is_none() {
        let img = egui::ColorImage::from_rgba_unmultiplied([*n, *n], rgba);
        art.arrival_tex = Some(painter.ctx().load_texture("home-arrival", img, egui::TextureOptions::NEAREST));
    }
    let size = (rect.height() * (0.03 + 0.5 * u * u)).max(px);
    let size = (size / px).round() * px;
    let c = pos2(rect.min.x + rect.width() * 0.6, rect.min.y + rect.height() * 0.45);
    if let Some(t) = &art.arrival_tex {
        painter.image(t.id(), Rect::from_center_size(c, vec2(size, size)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
}

impl HomeArt {
    /// The target's body for the trip out's end.
    pub fn set_arrival(&mut self, planet: &dft_sim::planet::Planet) {
        let n = 128usize;
        let rgb = dft_sim::render::whole(planet, n as u32);
        let mut rgba = vec![0u8; n * n * 4];
        for i in 0..n * n {
            let c = [rgb[i * 3], rgb[i * 3 + 1], rgb[i * 3 + 2]];
            let space = lum(c) < 14.0;
            rgba[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], if space { 0 } else { 255 }]);
        }
        self.arrival = Some((n, rgba));
        self.arrival_tex = None;
    }
}
