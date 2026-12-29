//! Galaxy viewer (Benjamin, 29 Dec 2026: "make me a galaxy viewer where I can drag the mouse
//! around and right click to be placed elsewhere in the galaxy").
//!
//! The game's own sky (galaxy.rs, the same code the game draws behind every body), seen from any
//! point of the galaxy. Drag with the left button to look round (the sky wraps all the way round),
//! the wheel zooms, a right click puts you somewhere else: on the map (bottom right) exactly where
//! you click, anywhere else at a random place in the disc. The map is the galaxy from above, the
//! marker where you are.
//!
//! Options (for testing): --at x,y (kpc) --shot <file.png> (save a picture once the sky is made,
//! and quit) --corner (off screen, out of the taskbar, unfocused: Claude's test runs).
use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, egui};
use dft_sim::noise::{hash, unit};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[allow(dead_code)]
#[path = "../galaxy.rs"]
mod galaxy;

use galaxy::{Galaxy, Spot, H, W};

/// The map's size on screen (px) and in samples.
const MAP_PX: f32 = 240.0;
const MAP_N: usize = 200;

#[derive(Resource)]
struct Viewer {
    g: Galaxy,
    pos: [f64; 3],
    /// Moves so far (each move its own view frame and star field).
    moves: u64,
    /// The sky being made, and the one shown.
    making: Option<Arc<Mutex<Option<Vec<u8>>>>>,
    sky: Option<egui::TextureHandle>,
    map: Option<egui::TextureHandle>,
    /// Where the view looks (texels of the panorama: its middle) and how big a texel is (px).
    look: (f64, f64),
    zoom: f64,
    fonts_set: bool,
    shot: Option<PathBuf>,
    frames: u32,
}

impl Viewer {
    /// Go to `pos` and start making its sky.
    fn go(&mut self, pos: [f64; 3]) {
        self.pos = pos;
        self.moves += 1;
        let (g, view_seed, star_seed) = (self.g, 1000 + self.moves * 7919, hash(self.g.seed, self.moves as i64, 3, 0x6A7));
        let slot = Arc::new(Mutex::new(None));
        let out = slot.clone();
        std::thread::spawn(move || {
            let spot = Spot::at(pos, view_seed);
            let px = galaxy::sky_at(&g, &spot, star_seed, 1.0);
            *out.lock().unwrap() = Some(px);
        });
        self.making = Some(slot);
    }

    /// A random place in the disc: where stars are (weighted toward the middle, as the disc is).
    fn random_spot(&self) -> [f64; 3] {
        let k = self.moves as i64;
        let u = |a: i64| unit(hash(self.g.seed, k, a, 0x5107));
        let r = 1.5 + (self.g.radius * 0.9 - 1.5) * u(1).sqrt();
        let a = std::f64::consts::TAU * u(2);
        [r * a.cos(), r * a.sin(), (u(3) - 0.5) * 0.06]
    }

    /// Where you are, in words.
    fn place(&self) -> String {
        let r = self.pos[0].hypot(self.pos[1]);
        let (arm, _) = self.g.arm(self.pos[0], self.pos[1]);
        let ly = r * 3262.0;
        let zone = if r < self.g.rb * 1.5 {
            "IN THE BULGE"
        } else if arm > 0.6 {
            "IN AN ARM"
        } else if arm > 0.25 {
            "AT AN ARM'S EDGE"
        } else {
            "BETWEEN THE ARMS"
        };
        format!("{:.1} KPC FROM THE CORE ({:.0} LY)  ·  {zone}", r, ly)
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let g = Galaxy::new(galaxy::HOME_GALAXY);
    let mut v = Viewer { g, pos: [0.0; 3], moves: 0, making: None, sky: None, map: None, look: (W as f64 * 0.5, H as f64 * 0.5), zoom: 2.0, fonts_set: false, shot: None, frames: 0 };
    // (Where the game's own sky is seen from, at first: a body's spot.)
    let mut start = Spot::for_body(&g, 3007).pos;
    let corner = a.iter().any(|x| x == "--corner");
    let mut i = 0;
    while i < a.len() {
        let val = a.get(i + 1).cloned().unwrap_or_default();
        match a[i].as_str() {
            "--at" => {
                let p: Vec<f64> = val.split(',').filter_map(|x| x.parse().ok()).collect();
                if p.len() == 2 {
                    start = [p[0], p[1], 0.0];
                }
            }
            "--shot" => v.shot = Some(PathBuf::from(val)),
            "--corner" => {
                i += 1;
                continue;
            }
            _ => {}
        }
        i += 2;
    }
    // (Looking along the band at first, toward the core's glow, as the game does.)
    v.go(start);
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "The Dark Forest Theory · Galaxy viewer".into(),
                resolution: WindowResolution::new(1400, 820),
                position: if corner { bevy::window::WindowPosition::At(IVec2::new(-32000, -32000)) } else { bevy::window::WindowPosition::Automatic },
                skip_taskbar: corner,
                focused: !corner,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin::default())
        .insert_resource(ClearColor(Color::srgb_u8(2, 2, 4)))
        .insert_resource(v)
        .add_systems(Startup, |mut c: Commands| {
            c.spawn(Camera2d);
        })
        .add_systems(Update, test_shot)
        .add_systems(EguiPrimaryContextPass, ui)
        .run();
}

/// The game's own font (DFT Block, its soft cut) for every word.
fn set_fonts(ctx: &egui::Context) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets").join("fonts").join("dft-block-soft.ttf");
    let Ok(bytes) = std::fs::read(&path) else { return };
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("dft".into(), Arc::new(egui::FontData::from_owned(bytes)));
    for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        fonts.families.entry(fam).or_default().insert(0, "dft".into());
    }
    ctx.set_fonts(fonts);
}

fn nearest_repeat() -> egui::TextureOptions {
    egui::TextureOptions { magnification: egui::TextureFilter::Nearest, minification: egui::TextureFilter::Nearest, wrap_mode: egui::TextureWrapMode::Repeat, ..Default::default() }
}

/// The galaxy from above: its old stars gold, its young ones teal, its dust dark.
fn make_map(g: &Galaxy) -> egui::ColorImage {
    let span = g.radius * 1.25;
    let mut px = vec![egui::Color32::BLACK; MAP_N * MAP_N];
    let mut lum = Vec::with_capacity(MAP_N * MAP_N);
    let mut raw = Vec::with_capacity(MAP_N * MAP_N);
    for j in 0..MAP_N {
        for i in 0..MAP_N {
            let x = (i as f64 / MAP_N as f64 * 2.0 - 1.0) * span;
            let y = (1.0 - j as f64 / MAP_N as f64 * 2.0) * span;
            let (o, yy, d) = g.at([x, y, 0.0]);
            raw.push((o, yy, d));
            lum.push(o + yy);
        }
    }
    let mut sorted = lum.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let top = sorted[(sorted.len() as f64 * 0.995) as usize].max(1e-9);
    for (k, (o, yy, d)) in raw.into_iter().enumerate() {
        let tone = |v: f64| 1.0 - (-2.2 * v / top).exp();
        let (o, yy) = (tone(o), tone(yy));
        let veil = (-d * 0.25).exp();
        let c = [(o * 1.0 + yy * 0.4) * veil, (o * 0.8 + yy * 0.84) * veil, (o * 0.5 + yy * 0.95) * veil];
        let q = |v: f64| ((v.clamp(0.0, 1.0)).powf(1.0 / 2.2) * 255.0) as u8;
        px[k] = egui::Color32::from_rgb(q(c[0]), q(c[1]), q(c[2]));
    }
    egui::ColorImage::new([MAP_N, MAP_N], px)
}

fn ui(mut contexts: EguiContexts, mut v: ResMut<Viewer>) -> Result {
    let ctx = contexts.ctx_mut()?.clone();
    if !v.fonts_set {
        set_fonts(&ctx);
        v.fonts_set = true;
    }
    if v.map.is_none() {
        let img = make_map(&v.g);
        v.map = Some(ctx.load_texture("galaxy-map", img, egui::TextureOptions::NEAREST));
    }
    // A sky finished making: shown.
    let done = v.making.as_ref().and_then(|m| m.lock().unwrap().take());
    if let Some(px) = done {
        v.making = None;
        let img = egui::ColorImage::from_rgba_unmultiplied([W, H], &px);
        v.sky = Some(ctx.load_texture("galaxy-sky", img, nearest_repeat()));
    }
    v.frames += 1;
    let map_rect = {
        let screen = ctx.content_rect();
        egui::Rect::from_min_size(egui::pos2(screen.max.x - MAP_PX - 14.0, screen.max.y - MAP_PX - 14.0), egui::vec2(MAP_PX, MAP_PX))
    };
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::new("sky")).fixed_pos(screen.min).order(egui::Order::Background).show(&ctx, |ui| {
        let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
        // Drag to look round; the wheel zooms about the middle.
        if resp.dragged_by(egui::PointerButton::Primary) {
            let d = resp.drag_delta();
            let z = v.zoom;
            v.look.0 -= d.x as f64 / z;
            v.look.1 -= d.y as f64 / z;
        }
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if resp.hovered() && scroll != 0.0 {
            v.zoom = (v.zoom * (1.0 + scroll as f64 * 0.002)).clamp(1.0, 8.0);
        }
        // (Up and down only as far as the poles.)
        let half_h = rect.height() as f64 / v.zoom / 2.0;
        v.look.1 = v.look.1.clamp(half_h.min(H as f64 / 2.0), (H as f64 - half_h).max(H as f64 / 2.0));
        v.look.0 = v.look.0.rem_euclid(W as f64);
        let painter = ui.painter();
        if let Some(tex) = &v.sky {
            let (tw, th) = (rect.width() as f64 / v.zoom, rect.height() as f64 / v.zoom);
            let u0 = (v.look.0 - tw / 2.0) / W as f64;
            let v0 = (v.look.1 - th / 2.0) / H as f64;
            let uv = egui::Rect::from_min_max(egui::pos2(u0 as f32, v0 as f32), egui::pos2((u0 + tw / W as f64) as f32, (v0 + th / H as f64) as f32));
            painter.image(tex.id(), rect, uv, egui::Color32::WHITE);
        }
        // Right click: on the map, there; anywhere else, somewhere at random.
        if resp.secondary_clicked() && v.making.is_none() {
            if let Some(p) = resp.interact_pointer_pos() {
                let to = if map_rect.contains(p) {
                    let span = v.g.radius * 1.25;
                    let fx = ((p.x - map_rect.min.x) / MAP_PX) as f64 * 2.0 - 1.0;
                    let fy = 1.0 - ((p.y - map_rect.min.y) / MAP_PX) as f64 * 2.0;
                    [fx * span, fy * span, 0.0]
                } else {
                    v.random_spot()
                };
                v.go(to);
            }
        }
    });
    // The map, and where you are on it.
    egui::Area::new(egui::Id::new("map")).fixed_pos(map_rect.min).order(egui::Order::Foreground).interactable(false).show(&ctx, |ui| {
        let (r, _) = ui.allocate_exact_size(egui::vec2(MAP_PX, MAP_PX), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(r.expand(4.0), 0.0, egui::Color32::from_rgba_unmultiplied(0, 0, 0, 190));
        if let Some(m) = &v.map {
            p.image(m.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
        }
        let span = v.g.radius * 1.25;
        let at = egui::pos2(r.min.x + ((v.pos[0] / span + 1.0) * 0.5) as f32 * MAP_PX, r.min.y + ((1.0 - v.pos[1] / span) * 0.5) as f32 * MAP_PX);
        let lamp = egui::Color32::from_rgb(240, 170, 90);
        for (dx, dy) in [(-6.0, 0.0), (6.0, 0.0), (0.0, -6.0), (0.0, 6.0)] {
            p.rect_filled(egui::Rect::from_center_size(at + egui::vec2(dx, dy), egui::vec2(3.0, 3.0)), 0.0, lamp);
        }
        p.rect_filled(egui::Rect::from_center_size(at, egui::vec2(3.0, 3.0)), 0.0, egui::Color32::WHITE);
    });
    // Where you are, and how to move.
    let k = (ctx.content_rect().height() / 820.0).clamp(0.8, 1.6);
    let place = v.place();
    let making = v.making.is_some();
    egui::Area::new(egui::Id::new("hud")).fixed_pos(egui::pos2(14.0, 14.0)).order(egui::Order::Foreground).interactable(false).show(&ctx, |ui| {
        egui::Frame::NONE.fill(egui::Color32::from_rgba_unmultiplied(0, 0, 0, 170)).inner_margin(egui::Margin::same(10)).show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.label(egui::RichText::new("GALAXY VIEWER").size(20.0 * k).color(egui::Color32::from_rgb(220, 220, 215)));
            ui.label(egui::RichText::new(place).size(14.0 * k).color(egui::Color32::from_rgb(240, 170, 90)));
            ui.label(egui::RichText::new(if making { "MAKING THE SKY..." } else { "DRAG  LOOK ROUND    WHEEL  ZOOM    RIGHT-CLICK  MOVE (ON THE MAP: THERE)" }).size(12.0 * k).color(egui::Color32::from_rgb(160, 160, 155)));
        });
    });
    ctx.request_repaint();
    Ok(())
}

/// With --shot: a picture once the sky is shown, then quit.
fn test_shot(mut commands: Commands, mut v: ResMut<Viewer>, mut exit: MessageWriter<AppExit>, mut wait: Local<u32>) {
    let Some(path) = v.shot.clone() else { return };
    if v.sky.is_none() {
        return;
    }
    *wait += 1;
    if *wait == 20 {
        commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(path));
    }
    if *wait == 60 {
        v.shot = None;
        exit.write(AppExit::Success);
    }
}
