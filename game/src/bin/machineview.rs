//! Machine viewer: the swarm's generated machines drawn to pictures, with the
//! game's own drawing code (src/machines.rs), for the critics to look at and
//! iterate on without rebuilding the game (Benjamin, 13 Dec 2026: "a model
//! viewer application that lets the art critic not have to sit through
//! multiple rebuilds and rapidly iterate art"; "add animation to the viewer so
//! the cinematic critic can view it as well").
//!
//! No window: it writes PNG sheets (and a text legend saying what each panel
//! is) and exits. The body plans' numbers come from data/machines.toml, and
//! `--set` tries others for this run only, so changing a number needs no
//! build.
//!
//!   cargo run --release --bin machineview -- [options]
//!     --out DIR        where the pictures go (default out/machines)
//!     --seed N         the body seed the designs come from (default 77001,
//!                      the Dev planet)
//!     --set k=v,...    numbers over data/machines.toml (see --params)
//!     --params         print every number in force and exit
//!     --watch          stay running; draw again whenever data/machines.toml
//!                      changes (half a second's poll)
//!
//! It writes:
//!   sheet.png  every cutter design at 0.05, 0.1 and 0.2 m a pixel, eight of
//!              them through their sixteen turns, every hauler at 0.1 m a
//!              pixel (hold empty, half, full in turn), and all of them at
//!              0.4 and 1.5 m a pixel; each on a strip of ground at that
//!              zoom, so the grain can be compared;
//!   anim.png   a hauler hovering (16 frames over 4 s), flying with its vents
//!              lit (16 frames over 4 s), turning through its steps, and
//!              cutters' eyes pulsing (12 frames over 4 s);
//!   frames/    the hovering and flying frames one by one (anim-hover-NN.png,
//!              anim-fly-NN.png), for flipping through;
//!   accumulator.png, accumulator-walk.png  the Accumulator standing at its
//!              seven turns by its five devices, and walking (0.5 m a pixel);
//!   legend.txt what each panel is, where, at what zoom, and the numbers used.
//! The light pass (lamps lighting the hull and ground) is the game's, not
//! drawn here: lamps show as their own blocks only.
// (No console window: machine-viewer.bat starts it in a window of its own.)
#![cfg_attr(windows, windows_subsystem = "windows")]
#[path = "../machines.rs"]
#[allow(dead_code)]
mod machines;
#[path = "../energy_art.rs"]
#[allow(dead_code)]
mod energy_art;
#[path = "../acc_devices.rs"]
#[allow(dead_code)]
mod acc_devices;
#[path = "../acc_parts.rs"]
#[allow(dead_code)]
mod acc_parts;
#[path = "../parts.rs"]
#[allow(dead_code)]
mod parts;
#[path = "../eships.rs"]
#[allow(dead_code)]
mod eships;
/// (The game's light pass: the viewer has none.)
#[allow(dead_code)]
mod fx {
    pub fn emit(_x: f64, _y: f64, _r: f64, _c: [f32; 3], _i: f32) {}
}
/// (The viewer has no simulation: drawing runs on rayon's own pool.)
mod sim {
    pub fn on_draw_pool<R: Send>(f: impl FnOnce() -> R + Send) -> R {
        f()
    }
}
/// (The game's live tuning, here always the code's own values.)
#[allow(dead_code)]
mod tune {
    pub fn screen(_name: &str, default: f64) -> f64 {
        default
    }
    pub fn unreal(_part: dft_sim::spectacle::Part) -> f64 {
        1.0
    }
}

use bevy::math::Vec2;
use machines::{B, Design, HaulerLook, Metal, Screen};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

const SKY: [u8; 3] = [10, 11, 14];

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[u8; 3]>,
}

fn to_srgb(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.0031308 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0).round() as u8
}

impl Canvas {
    fn new(w: usize, h: usize) -> Canvas {
        Canvas { w, h, px: vec![SKY; w * h] }
    }
    fn rect(&mut self, x0: i64, y0: i64, x1: i64, y1: i64, c: [u8; 3]) {
        for y in y0.max(0)..y1.min(self.h as i64) {
            for x in x0.max(0)..x1.min(self.w as i64) {
                self.px[y as usize * self.w + x as usize] = c;
            }
        }
    }
    /// The machines' quads (two triangles each, axis-aligned, screen pixels
    /// from a panel's middle, y up) into the panel whose middle is (cx, cy).
    fn quads(&mut self, cx: f32, cy: f32, pos: &[[f32; 3]], col: &[[f32; 4]]) {
        for (q, c) in pos.chunks(6).zip(col.chunks(6)) {
            let (mut x0, mut x1, mut y0, mut y1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for v in q {
                x0 = x0.min(v[0]);
                x1 = x1.max(v[0]);
                y0 = y0.min(v[1]);
                y1 = y1.max(v[1]);
            }
            let k = [to_srgb(c[0][0]), to_srgb(c[0][1]), to_srgb(c[0][2])];
            // (y up on screen, down in the picture.)
            self.rect((cx + x0).round() as i64, (cy - y1).round() as i64, (cx + x1).round() as i64, (cy - y0).round() as i64, k);
        }
    }
    /// A strip of ground at `mpp`: rock in cells a ground cell across (a
    /// pixel's worth of whole metres zoomed out), two tones with each cell's
    /// own shade, its top at picture row `top`, over [x0, x1).
    fn ground(&mut self, x0: usize, x1: usize, top: usize, bottom: usize, mpp: f64) {
        let g = mpp.ceil().max(1.0);
        let cell = g / mpp;
        let mut y = top as f64;
        let mut row = 0i64;
        while y < bottom as f64 {
            let mut x = x0 as f64;
            let mut col = 0i64;
            while x < x1 as f64 {
                let h = dft_sim::noise::unit(dft_sim::noise::hash(7, col, row, 0x6A0D)) as f32;
                let band = ((row as f64 * g / 6.0).floor() as i64).rem_euclid(2) as f32;
                let k = 0.30 + 0.06 * band + 0.08 * h;
                let c = [(k * 255.0) as u8, (k * 0.92 * 255.0) as u8, (k * 0.84 * 255.0) as u8];
                self.rect(x.round() as i64, y.round() as i64, (x + cell).round() as i64, (y + cell).round() as i64, c);
                x += cell;
                col += 1;
            }
            y += cell;
            row += 1;
        }
    }
    /// A thin divider line between panels (interface, not the game's art).
    fn rule(&mut self, y: usize) {
        self.rect(0, y as i64, self.w as i64, y as i64 + 1, [40, 44, 52]);
    }
    fn save(&self, path: &Path) {
        std::fs::write(path, self.png()).unwrap_or_else(|e| panic!("can't write {}: {e}", path.display()));
    }
    /// The picture as PNG bytes.
    fn png(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut buf, self.w as u32, self.h as u32);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            let mut wr = enc.write_header().unwrap();
            let data: Vec<u8> = self.px.iter().flat_map(|p| p.iter().copied()).collect();
            wr.write_image_data(&data).unwrap();
        }
        buf
    }
}

/// A made-up hold's worth of rock colours (rows from the bottom).
fn ore(w: usize, h: usize, k: u64) -> Vec<[u8; 3]> {
    let tones = [[118u8, 98, 80], [92, 88, 84], [140, 112, 84], [104, 82, 70], [150, 120, 70]];
    (0..w * h).map(|i| tones[(dft_sim::noise::hash(k, i as i64, 0, 0x0EE) % tones.len() as u64) as usize]).collect()
}

const LC: [f32; 3] = [0.25, 0.85, 0.45];

fn lamp_at(t: f64, phase: f64) -> f32 {
    (0.62 + 0.38 * (std::f64::consts::TAU * t / 4.0 - phase).sin()) as f32
}

/// One hauler drawn at (cx, cy) of the canvas.
#[allow(clippy::too_many_arguments)]
fn hauler(cv: &mut Canvas, cx: f32, cy: f32, mpp: f64, d: &Design, id: u32, fill: f32, ext: f32, thrust: bool, angle: f32, right: bool, t: f64) {
    hauler_yaw(cv, cx, cy, mpp, d, id, fill, ext, thrust, angle, right, t, 0, [0; machines::HAULER_LEVER_N]);
}

/// As `hauler`, a face-on one turned `yaw` steps toward (+) or away.
#[allow(clippy::too_many_arguments)]
fn hauler_yaw(cv: &mut Canvas, cx: f32, cy: f32, mpp: f64, d: &Design, id: u32, fill: f32, ext: f32, thrust: bool, angle: f32, right: bool, t: f64, yaw: i32, tiers: machines::HaulerTiers) {
    let scr = Screen { mpp, w: 2.0, h: 2.0 };
    let (_, _, hw, hh) = machines::hold_box(d);
    let o = ore(hw, hh, id as u64);
    let full = (fill.clamp(0.0, 1.0) * d.hold.len() as f32).round() as usize;
    let look = HaulerLook { id, right, angle, ext, thrust, full, ore: &o, lc: LC, lamp: lamp_at(t, id as f64), t, reach: None, yaw, tiers, refit: None };
    let (mut pos, mut col, mut lights) = (Vec::new(), Vec::new(), Vec::new());
    machines::draw_hauler(&scr, Vec2::ZERO, d, &look, &mut pos, &mut col, &mut lights);
    cv.quads(cx, cy, &pos, &col);
}

/// One cutter at (cx, cy) facing `dir`.
#[allow(clippy::too_many_arguments)]
fn cutter(cv: &mut Canvas, cx: f32, cy: f32, mpp: f64, baked: &[machines::Baked], id: u64, dir: (f32, f32), lamp: f32, cargo: Option<[f32; 3]>) {
    let scr = Screen { mpp, w: 2.0, h: 2.0 };
    let (mut pos, mut col) = (Vec::new(), Vec::new());
    machines::draw_cutter(baked, &scr, Vec2::ZERO, id, dir, 1, LC, lamp, cargo, &mut pos, &mut col);
    cv.quads(cx, cy, &pos, &col);
}

/// Cutter `k` of the designs, by an id that picks it (draw_cutter picks by
/// the id's hash).
fn id_for(k: usize, n: usize) -> u64 {
    (0u64..200_000).find(|&id| (dft_sim::noise::hash(id, 0, 0, 0xC0_77) % n as u64) as usize == k).unwrap_or(k as u64)
}

fn draw_all(out: &Path, seed: u64) -> String {
    let p = machines::params();
    let mut legend = String::new();
    let cutters = machines::cutter_designs(seed);
    let baked: Vec<machines::Baked> = cutters.iter().map(machines::bake_design).collect();
    let nc = baked.len();
    let ids: Vec<u64> = (0..nc).map(|k| id_for(k, nc)).collect();
    let hold_n = machines::hauler_hold_cells(5.0e6);
    let haulers = machines::haulers(seed, hold_n);
    let nh = haulers.len();
    let width = 1600usize;
    // ---- sheet.png ----
    let rows_c = [(0.05f64, 90usize), (0.1, 70), (0.2, 56)];
    let turn_h = 8 * 44 + 10;
    let hauler_h = 2 * 330;
    let small_h = [(0.4f64, 130usize), (1.5, 60)];
    let height = rows_c.iter().map(|r| r.1).sum::<usize>() + turn_h + hauler_h + small_h.iter().map(|r| r.1).sum::<usize>() + 8;
    let mut cv = Canvas::new(width, height);
    let mut y = 0usize;
    let _ = writeln!(legend, "sheet.png {width} x {height}; body seed {seed}; light pass not drawn.");
    for &(mpp, h) in &rows_c {
        let gy = y + h - 14;
        cv.ground(0, width, gy, y + h, mpp);
        let step = (width as f32 / nc as f32).min(48.0);
        for k in 0..nc {
            let cx = 24.0 + k as f32 * step;
            cutter(&mut cv, cx, (gy as f32) - 0.75 / mpp as f32 - 4.0, mpp, &baked, ids[k], (1.0, 0.0), 0.9, if k % 2 == 0 { Some([0.55, 0.45, 0.35]) } else { None });
        }
        let _ = writeln!(legend, "rows {y}-{}: all {nc} cutter designs facing right at {mpp} m a pixel (cargo shown on every other), over ground at that zoom", y + h);
        y += h;
        cv.rule(y);
    }
    // Turns: 8 designs, each through 16 turns at 0.05 m a pixel.
    for r in 0..8.min(nc) {
        for s in 0..16 {
            let a = s as f32 * std::f32::consts::TAU / 16.0;
            cutter(&mut cv, 30.0 + s as f32 * 60.0, (y + 24 + r * 44) as f32, 0.05, &baked, ids[r], (a.cos(), a.sin()), 0.9, None);
        }
    }
    let _ = writeln!(legend, "rows {y}-{}: cutter designs 0-7 (one per row) through their 16 turns (left to right, starting facing right, turning counter-clockwise) at 0.05 m a pixel", y + turn_h);
    y += turn_h;
    cv.rule(y);
    // Haulers at 0.1 m a pixel: six a row, two rows.
    for k in 0..nh.min(12) {
        let (r, c) = (k / 6, k % 6);
        let gy = y + r * 330 + 316;
        cv.ground(c * 266, (c + 1) * 266, gy, gy + 14, 0.1);
        let fill = [0.0f32, 0.5, 1.0][k % 3];
        hauler(&mut cv, (c * 266 + 133) as f32, (y + r * 330 + 120) as f32, 0.1, &haulers[k], k as u32 + 1, fill, 1.0, false, 0.0, true, 1.0);
    }
    let _ = writeln!(legend, "rows {y}-{}: hauler designs 0-{} (six a row) at 0.1 m a pixel, hovering, hold empty / half / full in turn, facing right, tentacles at rest", y + hauler_h, nh.min(12) - 1);
    y += hauler_h;
    cv.rule(y);
    for &(mpp, h) in &small_h {
        let gy = y + h - 10;
        cv.ground(0, width, gy, y + h, mpp);
        let step = width as f32 / (nh as f32 + nc.min(16) as f32 * 0.5 + 1.0);
        for k in 0..nh {
            hauler(&mut cv, step * (k as f32 + 0.8), (y + h / 2 - 8) as f32, mpp, &haulers[k], k as u32 + 1, 0.5, 1.0, false, 0.0, true, 1.0);
        }
        for k in 0..nc.min(16) {
            cutter(&mut cv, step * (nh as f32 + 0.8) + k as f32 * step * 0.5, (gy as f32) - 6.0, mpp, &baked, ids[k], (1.0, 0.0), 0.9, None);
        }
        let _ = writeln!(legend, "rows {y}-{}: every hauler (half full) then 16 cutters, at {mpp} m a pixel over ground at that zoom", y + h);
        y += h;
        cv.rule(y);
    }
    cv.save(&out.join("sheet.png"));
    // ---- anim.png ----
    let d = &haulers[0];
    let fw = 200usize;
    let rows = 4usize;
    let mut av = Canvas::new(16 * fw / 2, rows * 300);
    let frames = out.join("frames");
    let _ = std::fs::create_dir_all(&frames);
    let mut ay = 0usize;
    let _ = writeln!(legend, "anim.png {} x {}; hauler design 0 at 0.2 m a pixel unless said:", av.w, av.h);
    for (row, (name, ext, thrust)) in [("hover", 1.0f32, false), ("fly", 0.0, true)].iter().enumerate() {
        for f in 0..16 {
            let t = f as f64 * 0.25;
            let cx = (f % 8) * fw + fw / 2;
            let cy = ay + (f / 8) * 150 + 60;
            hauler(&mut av, cx as f32, cy as f32, 0.2, d, 1, 0.6, *ext, *thrust, 0.0, true, t);
            let mut one = Canvas::new(320, 320);
            hauler(&mut one, 160.0, 120.0, 0.1, d, 1, 0.6, *ext, *thrust, 0.0, true, t);
            one.save(&frames.join(format!("anim-{name}-{f:02}.png")));
        }
        let _ = writeln!(legend, "rows {ay}-{}: {name} ({}), 16 frames 0.25 s apart (left to right, two lines of eight); frames/anim-{name}-NN.png the same at 0.1 m a pixel", ay + 300, if *thrust { "settled 0, vents lit" } else { "settled 1, vents dark" });
        ay += 300;
        av.rule(ay);
        let _ = row;
    }
    // Turning: the angle in its 16 steps.
    for s in 0..16 {
        let a = s as f32 * std::f32::consts::TAU / 16.0;
        hauler(&mut av, ((s % 8) * fw + fw / 2) as f32, (ay + (s / 8) * 150 + 70) as f32, 0.25, d, 1, 0.6, 1.0, false, a, true, 1.0);
    }
    let _ = writeln!(legend, "rows {ay}-{}: turning through its 16 steps (counter-clockwise, 22.5 degrees each) at 0.25 m a pixel", ay + 300);
    ay += 300;
    av.rule(ay);
    // Cutters' eyes pulsing, 12 frames over 4 s, eight designs.
    for f in 0..12 {
        let t = f as f64 / 3.0;
        for r in 0..8.min(nc) {
            cutter(&mut av, (40 + f * 64) as f32, (ay + 30 + r * 32) as f32, 0.06, &baked, ids[r], (1.0, 0.0), lamp_at(t, r as f64 * 0.7), None);
        }
    }
    let _ = writeln!(legend, "rows {ay}-{}: cutter designs 0-7 (rows), eye pulse over 4 s in 12 frames (columns) at 0.06 m a pixel", ay + 300);
    av.save(&out.join("anim.png"));
    // ---- turns.png: face-on haulers (hauler.style = 3) at every turn ----
    if !haulers[0].vturns.is_empty() {
        let turns = machines::VOX_TURNS as i32;
        let (cw, ch) = (340i32, 300i32);
        let tw = (cw * turns) as usize;
        let rows = nh.min(4);
        let tall = rows as i32 * ch + 2 * 300 + 2 * 120;
        let mut tv = Canvas::new(tw, tall as usize);
        for k in 0..rows {
            for (i, yaw) in (-machines::VOX_TURN_MOST..=machines::VOX_TURN_MOST).enumerate() {
                let fill = [0.0f32, 0.5, 1.0][(i + k) % 3];
                hauler_yaw(&mut tv, (i as i32 * cw + cw / 2) as f32, (k as i32 * ch + 120) as f32, 0.1, &haulers[k], k as u32 + 1, fill, 1.0, false, 0.0, true, 1.0, yaw, [0; machines::HAULER_LEVER_N]);
            }
            tv.rule((k as i32 * ch + ch - 1) as usize);
        }
        let mut y = rows as i32 * ch;
        for (r, yaw) in [0, machines::VOX_TURN_MOST].into_iter().enumerate() {
            for s in 0..16 {
                let a = s as f32 * std::f32::consts::TAU / 16.0;
                hauler_yaw(&mut tv, ((s % 8) * 200 + 100) as f32, (y + (s / 8) * 150 + 75) as f32, 0.25, &haulers[0], 1, 0.6, 1.0, false, a, true, 1.0, yaw, [0; machines::HAULER_LEVER_N]);
            }
            let _ = r;
            y += 300;
            tv.rule(y as usize - 1);
        }
        for (r, mpp) in [0.4f64, 1.5].into_iter().enumerate() {
            tv.ground(0, tw, (y + 100) as usize, (y + 120) as usize, mpp);
            for k in 0..nh {
                let yaw = (k as i32 % turns) - machines::VOX_TURN_MOST;
                hauler_yaw(&mut tv, (k as i32 * 130 + 70) as f32, (y + 60) as f32, mpp, &haulers[k], k as u32 + 1, 0.5, 1.0, false, 0.0, true, 1.0, yaw, [0; machines::HAULER_LEVER_N]);
            }
            let _ = r;
            y += 120;
        }
        tv.save(&out.join("turns.png"));
        let _ = writeln!(legend, "turns.png {} x {}: face-on haulers (hauler.style = 3); light pass not drawn.", tw, tall);
        let _ = writeln!(legend, "rows 0-{}: designs 0-{} at 0.1 m a pixel, turned -45 to 45 degrees in 15-degree steps (left to right; hold empty / half / full in turn)", rows as i32 * ch, rows - 1);
        let _ = writeln!(legend, "next 300 rows: design 0 face on through its 16 steps upright to the body (0.25 m a pixel); next 300: the same turned 45 degrees");
        let _ = writeln!(legend, "last 240 rows: every design at 0.4 m a pixel, then at 1.5, each at a different turn, over ground");
    }
    // ---- accumulator.png, accumulator-walk.png ----
    {
        std::fs::write(out.join("accumulator.png"), acc_sheet_png(energy_art::ACC_SEED, 0, 0.5)).ok();
        let (walk, fw) = anim_png("accumulator", energy_art::ACC_SEED, 0, 0, 8, 0.5, [0; machines::HAULER_LEVER_N]);
        std::fs::write(out.join("accumulator-walk.png"), walk).ok();
        let _ = writeln!(legend, "\naccumulator.png: the Accumulator (the game's body seed, design 0) standing at 0.5 m a pixel: seven turns (rows, -45 to 45 degrees; the game draws accumulator.yaw) by the five devices (columns: furnace, fission, fusion, antimatter, black hole), over ground");
        let _ = writeln!(legend, "accumulator-walk.png: the same at the furnace, 8 frames ({fw} px each) through one cycle of four strides at 0.5 m a pixel, its smoke drawn as soot squares (the game pours fluid smoke)");
        let _ = writeln!(legend, "accumulator designs per body seed: {}", energy_art::acc_variants());
    }
    let _ = writeln!(legend, "\nnumbers in force (data/machines.toml, then --set):");
    for (k, v) in p.all() {
        let _ = writeln!(legend, "  {k} = {v}");
    }
    let _ = writeln!(legend, "\ncutter designs: {nc}; hauler designs: {nh} (hold {hold_n} cells)");
    std::fs::write(out.join("legend.txt"), &legend).ok();
    // (And as a script, for the self-refreshing page machine-viewer.bat
    // opens: a page opened from a file can load a script but not read text.)
    let js = format!("window.LEGEND = {:?};\n", legend);
    std::fs::write(out.join("legend.js"), js).ok();
    legend
}

// ---- The 3D previewer (--serve) ----------------------------------------
//
// Benjamin, 15 Dec 2026: "turn the machine viewer into a single 3d
// previewer that I can rotate around along with it's sprite sheet
// underneath that I can regenerate at will." machine-viewer.bat starts this
// and opens http://127.0.0.1:8765/ (this computer only): the page
// (tools/art/machine-previewer.html) draws a face-on hauler's block model,
// turned with the mouse, and under it the sprite sheet the game draws it
// from (seven turns by sixteen upright steps). Every request reads
// data/machines.toml afresh, so a saved change shows on the next
// regenerate.

const PREVIEWER: &str = include_str!("../../../tools/art/machine-previewer.html");

/// A query string's value for `k`, URL-decoded.
fn query(q: &str, k: &str) -> Option<String> {
    q.split('&').filter_map(|kv| kv.split_once('=')).find(|(a, _)| *a == k).map(|(_, v)| {
        let v = v.replace('+', " ");
        let b = v.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'%' && i + 2 < b.len() {
                if let Ok(x) = u8::from_str_radix(&v[i + 1..i + 3], 16) {
                    out.push(x);
                    i += 3;
                    continue;
                }
            }
            out.push(b[i]);
            i += 1;
        }
        String::from_utf8_lossy(&out).into_owned()
    })
}

/// The numbers for a request: data/machines.toml read afresh, the face-on
/// style, and the page's own `set` over them.
fn request_numbers(q: &str) {
    // (Only when the asked numbers or data/machines.toml changed: made
    // afresh, every machine's model is baked again, and the live view asked
    // every frame: a model a frame, about 50 ms.)
    static LAST: std::sync::Mutex<Option<(String, Option<std::time::SystemTime>)>> = std::sync::Mutex::new(None);
    let set = query(q, "set").unwrap_or_default();
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("data").join("machines.toml");
    let stamp = std::fs::metadata(&file).and_then(|m| m.modified()).ok();
    let key = (set.clone(), stamp);
    let mut last = LAST.lock().unwrap();
    if last.as_ref() == Some(&key) {
        return;
    }
    *last = Some(key);
    machines::set_overrides(&format!("hauler.style=3,{set}"));
}

/// A hauler design's block model as JSON: each block's place, colour
/// (sRGB hex, as the game paints it at its grime) and kind.
/// The hauler's hold cells at each cargo tier, from data/economy.toml's
/// hauler and data/levers.toml's cargo lever.
fn holds() -> [usize; 5] {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("data");
    let e = dft_sim::economy::Economy::load(&data.join("economy.toml").to_string_lossy()).ok();
    let cap = e.as_ref().map_or(5.0e6, |e| e.hauler.capacity_kg);
    let per = e.as_ref().map_or(1.5, |e| e.lever_mult("hauler", "cargo", 1));
    machines::hauler_holds(cap, per)
}

/// A request's tiers ("tiers=1,0,2,0,0": cargo, thrusters, loading and
/// unloading, durability, parts, energy; missing ones 0).
fn query_tiers(q: &str) -> machines::HaulerTiers {
    let mut t = [0u8; machines::HAULER_LEVER_N];
    // (Each tier as its own parameter, t0 to t5, as the generic page sends.)
    for (i, x) in t.iter_mut().enumerate() {
        if let Some(v) = query(q, &format!("t{i}")) {
            *x = v.trim().parse().unwrap_or(0).min(4);
        }
    }
    if let Some(v) = query(q, "tiers") {
        for (i, x) in v.split(',').take(machines::HAULER_LEVER_N).enumerate() {
            t[i] = x.trim().parse().unwrap_or(0).min(4);
        }
    }
    t
}

fn model_json(seed: u64, k: usize, fill: f32, tiers: machines::HaulerTiers) -> String {
    let p = machines::params();
    let hs = holds();
    let dseed = dft_sim::noise::hash(seed, k as i64, 1, 0x4A11);
    let v = machines::hauler_vox(dseed, &hs, tiers, &p);
    let designs = machines::haulers_t(seed, hs, tiers);
    let d = &designs[k.min(designs.len() - 1)];
    let (hx0, hy0, hw, hh) = machines::hold_box(d);
    let o = ore(hw, hh, k as u64 + 1);
    let full = (fill.clamp(0.0, 1.0) * v.hold.len() as f32).round() as usize;
    let hold_ix: std::collections::HashMap<(i32, i32, i32), usize> = v.hold.iter().enumerate().map(|(i, &c)| (c, i)).collect();
    let hex = |c: [f32; 3]| format!("#{:02x}{:02x}{:02x}", (c[0].clamp(0.0, 1.0) * 255.0) as u8, (c[1].clamp(0.0, 1.0) * 255.0) as u8, (c[2].clamp(0.0, 1.0) * 255.0) as u8);
    let mut cells: Vec<String> = Vec::new();
    let mut keys: Vec<&(i32, i32, i32)> = v.cells.keys().collect();
    keys.sort();
    for key in keys {
        let (x, y, z) = *key;
        let b = v.cells[key];
        let (c, kind) = match b {
            B::M(m) => (hex(m.rgb(machines::grime(dseed, x * 131 + z, y))), "m"),
            B::Hold => {
                let i = hold_ix.get(key).copied().unwrap_or(usize::MAX);
                if i < full {
                    let (u, w) = d.hold.get(i).copied().unwrap_or((hx0, hy0));
                    let c = o.get((w - hy0) as usize * hw + (u - hx0) as usize).copied().unwrap_or([100, 90, 80]);
                    (format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]), "hold")
                } else {
                    (hex(Metal::Dark.rgb(0.0)), "hold")
                }
            }
            B::Eye | B::Lamp => (hex(LC), if b == B::Eye { "eye" } else { "lamp" }),
            B::Vent => (hex(Metal::Dark.rgb(0.1)), "vent"),
            B::Cargo => (hex(Metal::Dark.rgb(0.0)), "m"),
        };
        cells.push(format!("[{x},{y},{z},\"{c}\",\"{kind}\"]"));
    }
    format!("{{\"seed\":{seed},\"design\":{k},\"designs\":{},\"hold\":{},\"cells\":[{}]}}", designs.len(), v.hold.len(), cells.join(","))
}

/// The Accumulator's block models (chassis, and the reactor hung under it)
/// for the 3D view, at device tier `tier`.
fn acc_model_json(seed: u64, k: usize, tier: u8) -> String {
    let n = energy_art::acc_variants();
    let k = k % n;
    let m = energy_art::model_for_turns(seed, k, tier);
    let p = machines::params();
    let hex = |c: [f32; 3]| format!("#{:02x}{:02x}{:02x}", (c[0].clamp(0.0, 1.0) * 255.0) as u8, (c[1].clamp(0.0, 1.0) * 255.0) as u8, (c[2].clamp(0.0, 1.0) * 255.0) as u8);
    let glow = energy_art::tier_glow(tier, 0.35);
    let mut cells: Vec<String> = Vec::new();
    let (ax, ay) = (m.rvox.anchor.0, m.rvox.anchor.1);
    let hang = p.get("accumulator.heart_hang").round() as i32;
    for (vox, off) in [(&m.vox, (0, 0, 0)), (&m.rvox, (m.vox.anchor.0 - ax, -hang - ay, 4))] {
        let mut keys: Vec<&(i32, i32, i32)> = vox.cells.keys().collect();
        keys.sort();
        for key in keys {
            let (x, y, z) = *key;
            let b = vox.cells[key];
            let (c, kind) = match b {
                B::M(mm) => (hex(mm.rgb(machines::grime(seed, x * 131 + z, y))), "m"),
                B::Hold => (hex([0.5, 0.39, 0.27]), "hold"),
                B::Eye | B::Lamp => (hex(LC), if b == B::Eye { "eye" } else { "lamp" }),
                B::Vent => (hex(glow), "vent"),
                B::Cargo => (hex(Metal::Dark.rgb(0.0)), "m"),
            };
            cells.push(format!("[{},{},{},\"{c}\",\"{kind}\"]", x + off.0, y + off.1, z + off.2));
        }
    }
    format!("{{\"seed\":{seed},\"design\":{k},\"designs\":{n},\"hold\":{},\"cells\":[{}]}}", m.vox.hold.len(), cells.join(","))
}

/// The Accumulator standing on flat ground (a planet of radius `R0`), for
/// the viewer's still pictures: design `k`, device tier `tier`.
const R0: f64 = 50_000.0;
fn acc_standing(k: usize, tier: u8) -> dft_sim::swarm::AccView {
    let a0 = std::f64::consts::FRAC_PI_2;
    let half = 0.6 * energy_art::acc_len() / R0;
    dft_sim::swarm::AccView {
        id: k as u32,
        a: a0,
        foot_a: [a0 - half, a0 - half / 3.0, a0 + half / 3.0, a0 + half],
        foot_r: [R0; 4],
        stride: None,
        walked: 0.0,
        tier,
        burning: true,
        burn_frac: 1.0,
        hopper: 0.5,
        charge: 0.6,
        // (The viewer's black hole fed for its growth, its jets half strong.)
        eaten_kg: 4.0e6,
        jet: 0.5,
        ground_rgb: [150, 140, 128],
        el: 0,
        trips: Vec::new(),
        mother_r: R0 + 160.0,
        dropped: -100.0,
        landed: -80.0,
        facing: -1.0,
        events: Vec::new(),
        g: 9.8,
        pit_r: 0.0,
        wake_s: 22.0,
        air_m: 0.0,
        impact_mps: 2000.0,
    }
}

/// One Accumulator standing, drawn whole (legs, reactor, chassis) by the
/// game's code at turn `yaw` into the panel whose middle is (cx, cy), with
/// ground under it.
fn acc_still(cv: &mut Canvas, cx: f32, cy: f32, x0: usize, x1: usize, bottom: usize, mpp: f64, seed: u64, k: usize, tier: u8, yaw: i32) {
    let a = acc_standing(k, tier);
    let p = energy_art::pose(&a, 0.0);
    let to_screen = |x: f64, y: f64| Vec2::new(((x - p.mid.0) / mpp) as f32, ((y - p.mid.1) / mpp) as f32);
    let gy = (cy - to_screen(0.0, R0).y).round().max(0.0) as usize;
    cv.ground(x0, x1, gy, bottom, mpp);
    let scr = Screen { mpp, w: 2.0, h: 2.0 };
    let (mut pos, mut col, mut lights) = (Vec::new(), Vec::new(), Vec::new());
    let mut puffs = energy_art::Puffs::default();
    energy_art::draw(&scr, &to_screen, &a, seed, Some(yaw), 0.0, 0.0, LC, 0.8, &mut pos, &mut col, &mut lights, &mut puffs, None);
    cv.quads(cx, cy, &pos, &col);
}

/// The Accumulator's sheet: its seven turns (rows, -45 to 45 degrees) by its
/// five devices (columns, furnace to black hole), standing, at `mpp` (at
/// least 0.4 m a pixel: it is 170 m long). The game draws it at one turn
/// (accumulator.yaw), so each row is a choice of how it is seen.
fn acc_sheet_png(seed: u64, k: usize, mpp: f64) -> Vec<u8> {
    let mpp = mpp.max(0.4);
    let fw = ((energy_art::acc_len() + 140.0) / mpp).ceil() as usize;
    let fh = ((energy_art::acc_frame_h() + 40.0) / mpp).ceil() as usize;
    let mut cv = Canvas::new(fw * 5, fh * machines::VOX_TURNS);
    for (row, yaw) in (-machines::VOX_TURN_MOST..=machines::VOX_TURN_MOST).enumerate() {
        for tier in 0..5u8 {
            let (cx, cy) = ((tier as usize * fw + fw / 2) as f32, (row * fh) as f32 + fh as f32 * 0.62);
            acc_still(&mut cv, cx, cy, tier as usize * fw, (tier as usize + 1) * fw, (row + 1) * fh, mpp, seed, k, tier, yaw);
            cv.rect(((tier as usize + 1) * fw) as i64 - 1, (row * fh) as i64, ((tier as usize + 1) * fw) as i64, ((row + 1) * fh) as i64, [40, 44, 52]);
        }
        cv.rule((row + 1) * fh - 1);
    }
    cv.png()
}

/// The Accumulator refitted from device `from` to `to`, at the turn the game
/// draws it, as a strip of frames: couriers coming down (3), the old stacks
/// taken down and the new ones built (8, each new block glowing as it is
/// fitted), done (1). Its chassis and reactor as baked; the legs, drawn live,
/// are left out.
fn acc_refit_png(seed: u64, k: usize, mpp: f64, from: u8, to: u8) -> Vec<u8> {
    use std::collections::HashSet;
    let mpp = mpp.max(0.3);
    let p = machines::params();
    let yi = (p.geti("accumulator.yaw").clamp(-3, 3) + 3) as usize;
    let hang = p.get("accumulator.heart_hang") as f32;
    let (old, new) = (energy_art::model_for_turns(seed, k, from), energy_art::model_for_turns(seed, k, to));
    let (oc, nc) = (&old.chassis[yi].cells, &new.chassis[yi].cells);
    let key = |c: &(i32, i32, B, i32, i8, f32)| (c.0, c.1, c.2);
    let ok: HashSet<_> = oc.iter().map(key).collect();
    let nk: HashSet<_> = nc.iter().map(key).collect();
    let mut gone: Vec<_> = oc.iter().filter(|c| !nk.contains(&key(c))).copied().collect();
    gone.sort_by_key(|c| -c.1);
    let mut added: Vec<_> = nc.iter().filter(|c| !ok.contains(&key(c))).copied().collect();
    added.sort_by_key(|c| c.1);
    let kept: Vec<_> = nc.iter().filter(|c| ok.contains(&key(c))).copied().collect();
    let ymax = oc.iter().chain(nc.iter()).map(|c| c.1).max().unwrap_or(60) as f64;
    let rh = new.reactor[yi].cells.iter().map(|c| -c.1).max().unwrap_or(40) as f64;
    let (top, bot) = (ymax + 30.0, hang as f64 + rh + 10.0);
    let fw = ((energy_art::acc_len() + 60.0) / mpp).ceil() as usize;
    let fh = ((top + bot) / mpp).ceil() as usize;
    let frames = 12usize;
    let mut cv = Canvas::new(fw * frames, fh);
    let scr = Screen { mpp, w: 2.0, h: 2.0 };
    let paint = |ras: &mut machines::Raster, c: &(i32, i32, B, i32, i8, f32), tier: u8, glow: bool| {
        let col = if glow {
            [LC[0] * 1.3, LC[1] * 1.3, LC[2] * 1.3]
        } else {
            match c.2 {
                B::M(mm) => mm.lit(c.5, c.4 as i32),
                B::Vent => energy_art::tier_glow(tier, 0.35),
                B::Lamp => [LC[0] * 0.8, LC[1] * 0.8, LC[2] * 0.8],
                B::Eye => LC,
                B::Hold => [0.5, 0.39, 0.27],
                _ => Metal::Dark.rgb(0.2),
            }
        };
        ras.put(c.0 as f32, c.1 as f32, machines::lin(col));
    };
    for f in 0..frames {
        let (cx, cy) = ((f * fw + fw / 2) as f32, (top / mpp) as f32);
        let (mut pos, mut col) = (Vec::new(), Vec::new());
        // (Building: the first half takes the old parts down, top first; the
        // second puts the new ones up, bottom first.)
        let prog = if f < 3 { 0.0f32 } else if f < 11 { (f - 3) as f32 / 7.0 } else { 1.0 };
        let gone_n = if f < 3 { 0 } else { ((prog * 2.0).min(1.0) * gone.len() as f32) as usize };
        let add_n = if f == 11 { added.len() } else { (((prog - 0.5) * 2.0).clamp(0.0, 1.0) * added.len() as f32) as usize };
        let tier = if prog >= 0.5 { to } else { from };
        let mut ras = machines::Raster::new(&scr, Vec2::ZERO, 0.0);
        for c in &new.reactor[yi].cells {
            ras.put(c.0 as f32, c.1 as f32 - hang, machines::lin(match c.2 { B::M(mm) => mm.lit(c.5, c.4 as i32), B::Vent => energy_art::tier_glow(tier, 0.35), _ => Metal::Dark.rgb(0.2) }));
        }
        for c in &kept {
            paint(&mut ras, c, tier, false);
        }
        for c in gone.iter().skip(gone_n) {
            paint(&mut ras, c, from, false);
        }
        let band = (added.len() / 12).max(1);
        for (i, c) in added.iter().take(add_n).enumerate() {
            paint(&mut ras, c, to, f < 11 && i + band >= add_n);
        }
        ras.flush(&mut pos, &mut col);
        // Couriers: coming down, then over the work's front, then gone.
        if f < 11 {
            let work: Vec<(i32, i32)> = if f < 3 {
                Vec::new()
            } else if prog < 0.5 {
                gone.iter().skip(gone_n).take(40).map(|c| (c.0, c.1)).collect()
            } else {
                added.iter().skip(add_n.saturating_sub(40)).take(40).map(|c| (c.0, c.1)).collect()
            };
            for i in 0..40usize {
                let (tx, ty) = match work.get(i * work.len().max(1) / 40) {
                    Some(&(x, y)) => (x as f32 / mpp as f32, (y as f32 + 2.0) / mpp as f32),
                    None => {
                        let u = dft_sim::noise::unit(dft_sim::noise::hash(i as u64, 3, 0, 5)) as f32;
                        let down = (f + 1) as f32 / 3.0;
                        ((u - 0.5) * fw as f32 * 0.8, cy * (1.0 - 0.7 * down))
                    }
                };
                machines::draw_courier(&scr, Vec2::new(tx, ty), i as u32, (0.0, -1.0), LC, 0.8, &mut pos, &mut col);
            }
        }
        cv.quads(cx, cy, &pos, &col);
        cv.rect(((f + 1) * fw) as i64 - 1, 0, ((f + 1) * fw) as i64, fh as i64, [40, 44, 52]);
    }
    cv.png()
}

/// A design's sprite sheet: its seven turns (rows, -45 to 45 degrees) by
/// its sixteen upright steps (columns), at `mpp` m a pixel.
fn sheet_png(seed: u64, k: usize, fill: f32, mpp: f64, tiers: machines::HaulerTiers) -> Vec<u8> {
    let designs = machines::haulers_t(seed, holds(), tiers);
    let d = &designs[k.min(designs.len() - 1)];
    // (Each cell as big as the design's widest picture and its arms need.)
    let reach = d.vturns.iter().flatten().map(|c| c.0.abs().max(c.1.abs())).max().unwrap_or(d.w.max(d.h)) as f64;
    let arms = machines::params().get("hauler.arm_long_max") + 3.0;
    let cell = ((2.0 * (reach + arms)) / mpp).ceil().clamp(60.0, 900.0) as usize;
    let mut cv = Canvas::new(cell * 16, cell * machines::VOX_TURNS);
    for (row, yaw) in (-machines::VOX_TURN_MOST..=machines::VOX_TURN_MOST).enumerate() {
        for s in 0..16usize {
            let a = s as f32 * std::f32::consts::TAU / 16.0;
            hauler_yaw(&mut cv, (s * cell + cell / 2) as f32, (row * cell + cell / 2) as f32, mpp, d, k as u32 + 1, fill, 1.0, true, a, true, 1.0, yaw, tiers);
        }
        cv.rule((row + 1) * cell - 1);
    }
    cv.png()
}

/// A refit from tiers `from` to `to`, face on and upright, as a strip of
/// frames: the couriers coming down (3 frames), building (8, the work from
/// start to end, each new block glowing as it is fitted), and done (1).
fn refit_png(seed: u64, k: usize, fill: f32, mpp: f64, from: machines::HaulerTiers, to: machines::HaulerTiers) -> Vec<u8> {
    let hs = holds();
    let olds = machines::haulers_t(seed, hs, from);
    let news = machines::haulers_t(seed, hs, to);
    let (old, new) = (&olds[k.min(olds.len() - 1)], &news[k.min(news.len() - 1)]);
    let reach = new.vturns.iter().flatten().map(|c| c.0.abs().max(c.1.abs())).max().unwrap_or(20) as f64;
    let arms = machines::params().get("hauler.arm_long_max") + 3.0;
    let cell = ((2.0 * (reach + arms)) / mpp).ceil().clamp(80.0, 700.0) as usize;
    let frames = 12usize;
    let mut cv = Canvas::new(cell * frames, cell + cell / 2);
    let scr = Screen { mpp, w: 2.0, h: 2.0 };
    let cells = machines::refit_cells(old, new, machines::VOX_TURN_MOST as usize, 0);
    let n = cells.len().min(90);
    for f in 0..frames {
        let (cx, cy) = ((f * cell + cell / 2) as f32, (cell / 2 + cell / 2) as f32);
        // (Coming down: -1 then the share of the way; building: 0 to 1.)
        let (prog, come) = if f < 3 { (-1.0f32, (f + 1) as f32 / 3.0) } else if f < 11 { ((f - 3) as f32 / 7.0, 1.0) } else { (1.0, 1.0) };
        let (d, refit) = if f == 11 { (new, None) } else { (new, Some((old, prog))) };
        let (_, _, hw, hh) = machines::hold_box(d);
        let o = ore(hw, hh, k as u64 + 1);
        let full = (fill.clamp(0.0, 1.0) * d.hold.len() as f32).round() as usize;
        let look = HaulerLook { id: k as u32 + 1, right: true, angle: 0.0, ext: 1.0, thrust: false, full, ore: &o, lc: LC, lamp: 0.8, t: 1.0, reach: None, yaw: 0, tiers: if f == 11 { to } else { from }, refit };
        let (mut pos, mut col, mut lights) = (Vec::new(), Vec::new(), Vec::new());
        machines::draw_hauler(&scr, Vec2::ZERO, d, &look, &mut pos, &mut col, &mut lights);
        // Its couriers: coming down from above, then on their blocks till each
        // is done, then going back up.
        if f < 11 {
            for i in 0..n {
                let (bx, by, turn, _, _) = cells[i * cells.len() / n.max(1)];
                let tx = (bx as f32 + 0.5) / mpp as f32;
                let ty = (by as f32 + 0.5) / mpp as f32;
                let top = cell as f32 * 0.6;
                let along = if prog < 0.0 { (come - 0.3 * dft_sim::noise::unit(dft_sim::noise::hash(i as u64, 7, 0, 1)) as f32).clamp(0.0, 1.0) } else if turn > prog { 1.0 } else { 1.0 - ((prog - turn) / 0.25).clamp(0.0, 1.0) };
                if along <= 0.0 {
                    continue;
                }
                let wind = (along * std::f32::consts::PI).sin() * 30.0 * ((i as f32) * 1.7).sin();
                let p = Vec2::new(tx + wind, ty + top * (1.0 - along));
                machines::draw_courier(&scr, p, i as u32, (0.0, 1.0), LC, 0.8, &mut pos, &mut col);
            }
        }
        cv.quads(cx, cy, &pos, &col);
        cv.rule(cell * frames);
    }
    cv.png()
}

/// An animation as a strip of `frames` frames side by side: the unit
/// `unit` ("accumulator", "ship" or "hauler") through one loop of its
/// moving parts, at `mpp`. Returns the PNG and each frame's width.
/// The Accumulator's walking numbers, as the game reads them
/// (data/economy.toml `[accumulator]`), read afresh each time.
fn acc_spec() -> dft_sim::economy::AccumulatorSpec {
    // (Kept while the file is unchanged: reading it costs more than a frame.)
    static KEPT: std::sync::Mutex<Option<(std::time::SystemTime, dft_sim::economy::AccumulatorSpec)>> = std::sync::Mutex::new(None);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("data").join("economy.toml");
    let stamp = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    if let (Some(st), Some((at, spec))) = (stamp, KEPT.lock().unwrap().as_ref()) {
        if *at == st {
            return spec.clone();
        }
    }
    let spec = match dft_sim::economy::Economy::load(path.to_str().unwrap_or("")) {
        Ok(e) => e.accumulator,
        Err(err) => {
            eprintln!("couldn't read data/economy.toml ({err}): walking it by the defaults");
            dft_sim::economy::AccumulatorSpec::default()
        }
    };
    if let Some(st) = stamp {
        *KEPT.lock().unwrap() = Some((st, spec.clone()));
    }
    spec
}

/// The viewer's live planet (Benjamin, 17 Dec: "move the viewer to an actual
/// sim of a planet instead of a mockup window ... I don't think it's worth the
/// effort to make mockup animation windows"): the dev planet, built as the
/// game builds it, run by the simulation itself with the Accumulator at the
/// device asked for. The mother swarm comes in over the top of the map, so
/// the Accumulator lands upright in view; the simulation is run on to its
/// landing, then stepped to the page's clock.
struct LivePlanet {
    sim: dft_sim::swarm::Sim,
    tier: u8,
    /// Game time when the page's clock was 0.
    t0: f64,
}

static LIVE: std::sync::Mutex<Option<LivePlanet>> = std::sync::Mutex::new(None);

const LIVE_BODY: &str = "dev-planet";

fn live_planet(tier: u8) -> Result<LivePlanet, String> {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("data");
    let text = std::fs::read_to_string(data.join("bodies").join(format!("{LIVE_BODY}.toml"))).map_err(|e| format!("{LIVE_BODY}: {e}"))?;
    let seed = dft_sim::spec::BodySpec::parse(&text)?.seed;
    let src = dft_sim::replay::BodySource { name: LIVE_BODY.into(), text, seed, glamour: 0.0, economy: vec![("acc_tier".into(), tier.to_string())] };
    let (planet, mut eco) = dft_sim::replay::build_planet(&data, &src)?;
    eco.seed_swarm.highest_start = false;
    let mut sim = dft_sim::swarm::Sim::new(dft_sim::world::World::shared(std::sync::Arc::new(planet)), eco);
    // (On to a little after it lands: a minute at a time until it stands.)
    let mut t = 30.0;
    while t < 600.0 {
        sim.run(t);
        if let Some(a) = sim.accumulator_views().first() {
            if a.landed + 3.0 < sim.time() {
                break;
            }
        }
        t += 30.0;
    }
    let t0 = sim.time();
    Ok(LivePlanet { sim, tier, t0 })
}

/// The live planet at game time `gt` of the page's clock (it is run on to
/// it, at most 3 game seconds a call so a frame never stalls; a clock run
/// back restarts it), drawn round its Accumulator; or why not.
fn live_frame(seed: u64, k: usize, tier: u8, gt: f64, mpp: f64) -> Canvas {
    let (fw, fh) = acc_frame_size(mpp);
    let mut guard = LIVE.lock().unwrap();
    let fresh = match guard.as_ref() {
        Some(lp) => lp.tier != tier,
        None => true,
    };
    if fresh {
        match live_planet(tier) {
            Ok(lp) => *guard = Some(lp),
            Err(e) => {
                eprintln!("the live planet: {e}");
                return Canvas::new(fw, fh);
            }
        }
    }
    let lp = guard.as_mut().unwrap();
    let target = lp.t0 + gt;
    let now = lp.sim.time();
    if target > now {
        lp.sim.run(target.min(now + 3.0));
    }
    // (The page's clock is a rate, not a place: run back, or more than the
    // simulation could keep up with, it is taken from where the simulation
    // is, so the planet never waits for the clock nor chases it.)
    if target < now || target > lp.sim.time() + 0.5 {
        lp.t0 = lp.sim.time() - gt;
    }
    draw_live(&lp.sim, seed, k, mpp, fw, fh)
}

/// The live planet drawn round its first Accumulator: the ground cell by
/// cell in its materials' colours (a little grain), the air, and the
/// Accumulator by the game's own code.
fn draw_live(sim: &dft_sim::swarm::Sim, seed: u64, _k: usize, mpp: f64, fw: usize, fh: usize) -> Canvas {
    let mut cv = Canvas::new(fw, fh);
    let Some(a) = sim.accumulator_views().into_iter().next() else { return cv };
    let now = sim.time();
    let p = energy_art::pose(&a, now);
    // (The view on its middle, a little raised, so it stands whole.)
    let r = p.mid.0.hypot(p.mid.1).max(1.0);
    let centre = (p.mid.0 + p.mid.0 / r * 20.0, p.mid.1 + p.mid.1 / r * 20.0);
    let (cx, cy) = ((fw / 2) as f32, (fh / 2) as f32);
    let w = &sim.world;
    let mats = &w.planet.mats;
    let air = w.planet.spec.atmosphere_m;
    let radius = w.planet.radius;
    let cells_x = (fw as f64 * mpp).ceil() as i64 + 2;
    let cells_y = (fh as f64 * mpp).ceil() as i64 + 2;
    let x0 = (centre.0 - fw as f64 * mpp / 2.0).floor() as i64;
    let y0 = (centre.1 - fh as f64 * mpp / 2.0).floor() as i64;
    for j in 0..cells_y {
        for i in 0..cells_x {
            let (x, y) = (x0 + i, y0 + j);
            let m = w.material(x, y);
            let c: [u8; 3] = if m == dft_sim::materials::VACUUM {
                // (The air thinning to space over its height.)
                let hgt = ((x as f64 + 0.5).hypot(y as f64 + 0.5) - radius).max(0.0);
                let k = (1.0 - hgt / air.max(1.0)).clamp(0.0, 1.0);
                [(10.0 + 18.0 * k) as u8, (11.0 + 22.0 * k) as u8, (14.0 + 34.0 * k) as u8]
            } else {
                let base = mats.get(m).colour;
                let g = dft_sim::noise::unit(dft_sim::noise::hash(x as u64, y, 0, 0x6A1)) as f32;
                let k = 0.85 + 0.15 * g;
                [(base[0] as f32 * k) as u8, (base[1] as f32 * k) as u8, (base[2] as f32 * k) as u8]
            };
            let sx0 = ((x as f64 - centre.0) / mpp + cx as f64).floor() as i64;
            let sy1 = (cy as f64 - (y as f64 - centre.1) / mpp).ceil() as i64;
            let sx1 = ((x as f64 + 1.0 - centre.0) / mpp + cx as f64).floor() as i64;
            let sy0 = (cy as f64 - (y as f64 + 1.0 - centre.1) / mpp).ceil() as i64;
            cv.rect(sx0, sy0, sx1.max(sx0 + 1), sy1.max(sy0 + 1), c);
        }
    }
    let to_screen = |x: f64, y: f64| Vec2::new(((x - centre.0) / mpp) as f32, ((y - centre.1) / mpp) as f32);
    let scr = Screen { mpp, w: 2.0, h: 2.0 };
    let ground = |q: (f64, f64)| -> (f64, f64) {
        let r = q.0.hypot(q.1).max(1.0);
        let (ux, uy) = (q.0 / r, q.1 / r);
        for k in -8..60 {
            let rr = r - k as f64;
            if w.material((ux * rr).floor() as i64, (uy * rr).floor() as i64) != dft_sim::materials::VACUUM {
                return (ux * (rr - 0.5), uy * (rr - 0.5));
            }
        }
        (ux * (r - 60.0), uy * (r - 60.0))
    };
    let (mut pos, mut col) = (Vec::new(), Vec::new());
    let mut lights = Vec::new();
    let mut puffs = energy_art::Puffs::default();
    energy_art::draw(&scr, &to_screen, &a, seed, None, now, now, LC, 0.8, &mut pos, &mut col, &mut lights, &mut puffs, Some(&ground));
    cv.quads(cx, cy, &pos, &col);
    // Its smoke, as soot blocks rising from where it is poured (the game
    // pours fluid smoke).
    for (si, &(sx, sy, side, _amt, _soot, steam)) in puffs.smoke.iter().enumerate() {
        for n in 0..10 {
            let age = ((now * 0.7 + n as f64 * 0.37 + si as f64 * 0.21) % 3.0) / 3.0;
            let rr = sx.hypot(sy).max(1.0);
            let (x, y) = (sx + side * 6.0 * age * -sy / rr + sx / rr * 30.0 * age, sy + side * 6.0 * age * sx / rr + sy / rr * 30.0 * age);
            let s0 = to_screen(x, y);
            let rad = ((1.0 + 5.0 * age) / mpp) as i64;
            let g = (40.0 + 30.0 * age) as u8;
            let c = if steam { [g + 120, g + 120, g + 125] } else { [g, g - 2, g - 4] };
            let (px, py) = ((cx + s0.x) as i64, (cy - s0.y) as i64);
            if age < 0.95 {
                cv.rect(px - rad, py - rad, px + rad, py + rad, c);
            }
        }
    }
    cv
}

/// The game's folder, and its program if built.
fn game_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn game_exe() -> Option<PathBuf> {
    let p = game_dir().join("target").join("release").join("dark-forest.exe");
    p.exists().then_some(p)
}

/// A recording of the real game (Benjamin, 17 Dec: the viewer's own drawing
/// was a mock-up; "Real game window"): the game started on the live planet's
/// body with the device asked for and the camera on the Accumulator,
/// filmed by its tape (game/src/tape.rs: each frame an exact step of game
/// time) from game time `from` for `secs` at `speed`, then made a GIF by
/// tools/film/tape.py. The game runs behind other windows and closes itself
/// when the film is done. Returns JSON as `record`.
fn record_game(tier: u8, from: f64, secs: f64, fps: f64, speed: f64, mpp: f64) -> String {
    let started = std::time::Instant::now();
    let names = ["furnace", "fission", "fusion", "antimatter", "black-hole"];
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let name = format!("game-accumulator-{}-{stamp}", names[tier.min(4) as usize]);
    let dir = recordings_dir();
    let frames_dir = dir.join(format!("{name}-frames"));
    let _ = std::fs::create_dir_all(&frames_dir);
    let gif = dir.join(format!("{name}.gif"));
    let esc = |p: &std::path::Path| p.display().to_string().replace('\\', "\\\\");
    let reply = |n: usize, err: &str| {
        let kb = std::fs::metadata(&gif).map(|m| m.len() / 1024).unwrap_or(0);
        format!(
            "{{\"name\":\"{name}\",\"gif\":\"{}\",\"frames\":\"{}\",\"n\":{n},\"kb\":{kb},\"seconds\":{:.1},\"error\":\"{}\"}}",
            esc(&gif),
            esc(&frames_dir),
            started.elapsed().as_secs_f64(),
            err.replace('"', "'")
        )
    };
    let Some(exe) = game_exe() else { return reply(0, "the game isn't built: run machine-viewer.bat again") };
    // (Each game second at `speed` is 60/speed frames; one kept in every
    // 60/fps plays back at `speed` times real time at `fps`.)
    let every = (60.0 / fps).round().max(1.0) as u32;
    let span = secs * speed;
    let plan = format!("{span:.2}@{speed}x/{every}");
    let run = std::process::Command::new(&exe)
        .current_dir(game_dir())
        .env("DFT_ACC_TIER", tier.to_string()).env("DFT_TOP_START", "1")
        .env("DFT_LOOK_ACC", format!("{mpp}"))
        .env("DFT_NO_RECORD", "1")
        .env("DFT_TAPE", &plan)
        .env("DFT_TAPE_DIR", &frames_dir)
        .env("DFT_TAPE_ZERO", format!("{from:.1}"))
        .args(["--body", LIVE_BODY, "--size", "1280x720", "--background", "--no-autosave"])
        // (Claude's test runs: over its own window, on its desktop.)
        .args(if std::env::var_os("DFT_VIEWER_CORNER").is_some() { vec!["--corner"] } else { vec![] })
        .output();
    if let Err(e) = run {
        return reply(0, &format!("couldn't start the game: {e}"));
    }
    let n = std::fs::read_dir(&frames_dir).map(|d| d.filter(|e| e.as_ref().is_ok_and(|e| e.file_name().to_string_lossy().ends_with(".png"))).count()).unwrap_or(0);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = std::process::Command::new("python")
        .arg(root.join("tools").join("film").join("tape.py"))
        .arg("gif")
        .arg(&frames_dir)
        .arg(&gif)
        .arg("0")
        .arg(format!("{span:.2}"))
        .args(["--speed", &format!("{speed}"), "--fps", &format!("{fps}"), "--w", "720"])
        .output();
    let err = match &out {
        Ok(o) if o.status.success() => String::new(),
        Ok(o) => String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("").to_string(),
        Err(e) => format!("couldn't run python: {e}"),
    };
    reply(n, &err)
}

/// Where the viewer's recordings go.
fn recordings_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("out").join("viewer-recordings")
}

/// Record the Accumulator's walk (see "/record"): its frames into a folder of
/// their own, then tools/film/gif.py makes the GIF. Returns JSON: the name,
/// the GIF's and frames' paths, how many frames, how long it took.
#[allow(clippy::too_many_arguments)]
fn record(seed: u64, k: usize, tier: u8, t0: f64, secs: f64, fps: f64, speed: f64, mpp: f64) -> String {
    let started = std::time::Instant::now();
    let names = ["furnace", "fission", "fusion", "antimatter", "black-hole"];
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let name = format!("accumulator-{}-{stamp}", names[tier.min(4) as usize]);
    let dir = recordings_dir();
    let frames_dir = dir.join(format!("{name}-frames"));
    let _ = std::fs::create_dir_all(&frames_dir);
    let n = (secs * fps).round().max(1.0) as usize;
    for i in 0..n {
        // (Game time: `speed` times real time, each frame an exact step of
        // the live planet's simulation.)
        let t = t0 + i as f64 / fps * speed;
        let cv = live_frame(seed, k, tier, t, mpp);
        let p = frames_dir.join(format!("shot-{:09.3}.png", i as f64 / fps));
        cv.save(&p);
    }
    let gif = dir.join(format!("{name}.gif"));
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let width = acc_frame_size(mpp).0;
    let out = std::process::Command::new("python")
        .arg(root.join("tools").join("film").join("gif.py"))
        .arg(&gif)
        .arg(format!("{fps}"))
        .arg("")
        .arg(format!("{width}"))
        .arg(&frames_dir)
        .output();
    let made = match &out {
        Ok(o) if o.status.success() => String::new(),
        Ok(o) => String::from_utf8_lossy(&o.stderr).lines().last().unwrap_or("").replace('"', "'"),
        Err(e) => format!("couldn't run python: {e}"),
    };
    let size_kb = std::fs::metadata(&gif).map(|m| m.len() / 1024).unwrap_or(0);
    println!("recorded {name}: {n} frames in {:.1} s, {size_kb} KB", started.elapsed().as_secs_f64());
    let esc = |p: &std::path::Path| p.display().to_string().replace('\\', "\\\\");
    format!(
        "{{\"name\":\"{name}\",\"gif\":\"{}\",\"frames\":\"{}\",\"n\":{n},\"kb\":{size_kb},\"seconds\":{:.1},\"error\":\"{}\"}}",
        esc(&gif),
        esc(&frames_dir),
        started.elapsed().as_secs_f64(),
        made
    )
}

/// A walking frame's size (px) at `mpp`.
fn acc_frame_size(mpp: f64) -> (usize, usize) {
    (((energy_art::acc_len() + 240.0) / mpp).ceil() as usize, ((energy_art::acc_frame_h() + 100.0) / mpp).ceil() as usize)
}

/// The Accumulator walking at `t` s, one frame: walked by the simulation's
/// own rules (`walk_on_flat`: its stride, its order of feet, its speed, from
/// data/economy.toml) and drawn by the game's code, so what the viewer plays
/// is what the game shows. The camera on its body, the ground scrolling
/// under it; couriers coming and going, its buffer rising and falling.
fn acc_walk_frame(spec: &dft_sim::economy::AccumulatorSpec, seed: u64, k: usize, tier: u8, t: f64, mpp: f64) -> Canvas {
    let (fw, fh) = acc_frame_size(mpp);
    let mut cv = Canvas::new(fw, fh);
    let r0 = 50_000.0f64;
    let a0 = std::f64::consts::FRAC_PI_2;
    let cycle = 4.0 * dft_sim::swarm::stride_s(spec);
    let scr = Screen { mpp, w: 2.0, h: 2.0 };
    // (Facing -1: walking toward smaller angle, leftward on screen.)
    let (body, foot_a, stride) = dft_sim::swarm::walk_on_flat(spec, a0, r0, -1.0, t);
    let trips: Vec<(bool, f64, f64, u16)> = (0..8).map(|i| {
        let start = (i as f64 * cycle / 8.0) - cycle / 4.0 + (t / cycle).floor() * cycle;
        (i % 2 == 1, start, start + cycle * 0.18, 0)
    }).collect();
    // (What the devices do to the world, shown on a schedule here: in the
    // game the simulation decides, minutes apart. Antimatter: a ground
    // strike every 20 s, a zap every 20 s; the black hole: a cutter
    // swallowed every 20 s, loose ground rising to it.)
    let (ca0, sa0) = (body.cos(), body.sin());
    let tan = (-sa0, ca0);
    let heart = (ca0 * (r0 + 64.0), sa0 * (r0 + 64.0));
    let ground = (ca0 * r0, sa0 * r0);
    let mut events = Vec::new();
    let cyc = (t / 20.0).floor();
    for c in [cyc - 1.0, cyc] {
        let base = c * 20.0;
        match tier {
            2 => {
                events.push((dft_sim::swarm::AccEventKind::Lash, ground.0 - tan.0 * 25.0, ground.1 - tan.1 * 25.0, base + 8.0, 1));
            }
            3 => {
                let off = 12.0 * ((c * 1.7).sin());
                events.push((dft_sim::swarm::AccEventKind::Flare, ground.0 + tan.0 * off, ground.1 + tan.1 * off, base + 12.0, 0));
                events.push((dft_sim::swarm::AccEventKind::Zap, heart.0 + tan.0 * 20.0 + ca0 * 8.0, heart.1 + tan.1 * 20.0 + sa0 * 8.0, base + 5.0, 1));
            }
            4 => {
                events.push((dft_sim::swarm::AccEventKind::EatCutters, heart.0 - tan.0 * 28.0 + ca0 * 10.0, heart.1 - tan.1 * 28.0 + sa0 * 10.0, base + 3.0, 1));
                for i in 0..40 {
                    let off = 25.0 * ((i as f64 * 2.3).sin());
                    events.push((dft_sim::swarm::AccEventKind::EatCell, ground.0 + tan.0 * off, ground.1 + tan.1 * off, base + i as f64 * 0.4, 1));
                }
            }
            _ => {}
        }
    }
    events.retain(|e| e.3 <= t + 1.0 && t - e.3 < 12.0);
    // (A strike's event is known a second before it goes off.)
    events.retain(|e| matches!(e.0, dft_sim::swarm::AccEventKind::Flare | dft_sim::swarm::AccEventKind::Lash) || e.3 <= t);
    let a = dft_sim::swarm::AccView {
        id: k as u32,
        a: body,
        foot_a,
        foot_r: [r0; 4],
        stride: Some(stride),
        walked: 0.0,
        tier,
        burning: true,
        burn_frac: 1.0,
        hopper: 0.5,
        charge: (0.55 + 0.35 * (t / cycle * std::f64::consts::TAU).sin()) as f32,
        eaten_kg: 4.0e6,
        // (Its jets rising and falling as it feeds.)
        jet: (0.5 + 0.45 * (t / 7.0).sin()) as f32,
        ground_rgb: [150, 140, 128],
        el: 0,
        trips,
        mother_r: r0 + 160.0,
        dropped: -100.0,
        landed: -80.0,
        facing: -1.0,
        events,
        g: 9.8,
        pit_r: 0.0,
        wake_s: 22.0,
        air_m: 0.0,
        impact_mps: 2000.0,
    };
    let p = energy_art::pose(&a, t);
    let to_screen = |x: f64, y: f64| Vec2::new(((x - p.mid.0) / mpp) as f32, ((y - p.mid.1) / mpp) as f32);
    let (cx, cy) = ((fw / 2) as f32, (fh as f32 * 0.5).round());
    // The ground: rock in bands that move with the world.
    let gy = (cy - to_screen(0.0, r0).y).round() as i64;
    for px in 0..fw {
        let wx = p.mid.0 + (px as f64 - fw as f64 / 2.0) * mpp;
        let cell = (wx / 2.0).floor() as i64;
        let shade = 46 + (dft_sim::noise::unit(dft_sim::noise::hash(cell as u64, 1, 0, 9)) * 14.0) as u8;
        cv.rect(px as i64, gy, px as i64 + 1, fh as i64, [shade, shade - 4, shade - 9]);
    }
    let (mut pos, mut col) = (Vec::new(), Vec::new());
    let mut lights = Vec::new();
    let mut puffs = energy_art::Puffs::default();
    energy_art::draw(&scr, &to_screen, &a, seed, None, t, t, LC, 0.8, &mut pos, &mut col, &mut lights, &mut puffs, None);
    cv.quads(cx, cy, &pos, &col);
    // Its smoke, drawn as soot blocks here (the game pours fluid smoke).
    for (si, &(sx, sy, side, _amt, _soot, _steam)) in puffs.smoke.iter().enumerate() {
        for n in 0..10 {
            let age = ((t * 0.7 + n as f64 * 0.37 + si as f64 * 0.21) % 3.0) / 3.0;
            let (x, y) = (sx + side * 6.0 * age, sy + 30.0 * age);
            let s0 = to_screen(x, y);
            let rr = ((1.0 + 5.0 * age) / mpp) as i64;
            let g = (40.0 + 30.0 * age) as u8;
            let (x0, y0) = ((cx + s0.x) as i64, (cy - s0.y) as i64);
            if age < 0.95 {
                cv.rect(x0 - rr, y0 - rr, x0 + rr, y0 + rr, [g, g - 2, g - 4]);
            }
        }
    }
    cv
}

fn anim_png(unit: &str, seed: u64, k: usize, tier: u8, frames: usize, mpp: f64, tiers: machines::HaulerTiers) -> (Vec<u8>, usize) {
    let frames = frames.clamp(2, 96);
    match unit {
        "accumulator" => {
            // One cycle of its walk (four strides), the frames spread evenly
            // through it; the live view asks for one frame at a time
            // (/frame.png) instead.
            let spec = acc_spec();
            let cycle = 4.0 * dft_sim::swarm::stride_s(&spec);
            let (fw, fh) = acc_frame_size(mpp);
            let mut strip = Canvas::new(fw * frames, fh);
            for f in 0..frames {
                let one = acc_walk_frame(&spec, seed, k, tier, cycle * f as f64 / frames as f64, mpp);
                for y in 0..fh {
                    let row = &one.px[y * fw..(y + 1) * fw];
                    strip.px[y * strip.w + f * fw..y * strip.w + (f + 1) * fw].copy_from_slice(row);
                }
            }
            (strip.png(), fw)
        }
        "ship" => {
            // The energy storage ships (eships.rs): each frame one kit, in order from `k`, a ship
            // of DFT_SHIP_SEGS segments (6; growing to 9), its tanks holding every kind of cell, its
            // fluid sloshing as from a turn (the time runs on with the frames).
            let segs = std::env::var("DFT_SHIP_SEGS").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(6).clamp(2, 9);
            let _ = tiers;
            let len = (0..eships::KIT_NAMES.len()).map(|i| eships::length(seed, segs, 9, i)).fold(0.0f32, f32::max) as f64;
            let (fw, fh) = (((len * 1.15) / mpp).ceil() as usize, ((len * 0.55) / mpp).ceil() as usize);
            let mut cv = Canvas::new(fw * frames, fh);
            let scr = Screen { mpp, w: 2.0, h: 2.0 };
            for f in 0..frames {
                let kit = (k + f) % eships::KIT_NAMES.len();
                let now = 1.0 + 2.5 * f as f64;
                let look = eships::Look { layers: [0.12, 0.14, 0.12, 0.1, 0.08], fill: 0.56, best_kind: 4, top_kind: 0, level: 4, inflow: true, outflow: true, lc: LC, lamp: 0.85, grav: (0.0, -1.0), roll: 0.0, bloom: None, show: eships::Show::TODAY, sway: 0.0 };
                let (mut pos, mut col) = (Vec::new(), Vec::new());
                eships::draw_still(&scr, Vec2::ZERO, seed, segs, 9, kit, &look, now, None, &mut pos, &mut col);
                cv.quads((f * fw + fw / 2) as f32, (fh / 2) as f32, &pos, &col);
                cv.rule(fh - 1);
            }
            (cv.png(), fw)
        }
        _ => {
            // A hauler: turning from one side to the other and back, thrusting,
            // its arms swaying, its hold filling.
            let designs = machines::haulers_t(seed, holds(), tiers);
            let d = &designs[k.min(designs.len() - 1)];
            let reach = d.vturns.iter().flatten().map(|c| c.0.abs().max(c.1.abs())).max().unwrap_or(20) as f64;
            let arms = machines::params().get("hauler.arm_long_max") + 3.0;
            let cell = ((2.0 * (reach + arms)) / mpp).ceil().clamp(80.0, 700.0) as usize;
            let mut cv = Canvas::new(cell * frames, cell);
            for f in 0..frames {
                let q = f as f64 / frames as f64;
                let yaw = (3.0 * (q * std::f64::consts::TAU).sin()).round() as i32;
                let t = q * 8.0;
                let fill = (0.5 + 0.5 * (q * std::f64::consts::TAU).cos()) as f32;
                hauler_yaw(&mut cv, (f * cell + cell / 2) as f32, (cell / 2) as f32, mpp, d, k as u32 + 1, fill, 1.0, true, 0.0, true, t, yaw, tiers);
                cv.rule(cell - 1);
            }
            (cv.png(), cell)
        }
    }
}

/// Every unit the viewer knows: its controls (each sent back as a query
/// parameter of its id) and the views it has. One entry here is all a new
/// unit needs to appear in the viewer (plus its model and its animation in
/// `model_for_unit` and `anim_png`).
const UNITS: &str = r#"[
 {"id":"hauler","name":"Hauler","about":"Carries the cutters' loads up to the mother swarm. Face-on block model, turned up to 45 degrees; its upgrades change its parts.",
  "sheet_title":"Sprite sheet: seven turns (rows, 45 degrees one way to 45 the other) by sixteen upright steps (columns)",
  "refit_title":"Refit: from one tier lower to the tiers set above (couriers coming down, building, done)",
  "controls":[
   {"id":"seed","label":"Body seed","kind":"seed","value":77001},
   {"id":"design","label":"Design","kind":"designs"},
   {"id":"fill","label":"Hold fill","kind":"range","min":0,"max":1,"step":0.25,"value":0.5},
   {"id":"t0","label":"Hold tier","kind":"range","min":0,"max":4,"step":1,"value":0},
   {"id":"t1","label":"Thrusters","kind":"range","min":0,"max":4,"step":1,"value":0},
   {"id":"t2","label":"Loading & unloading","kind":"range","min":0,"max":4,"step":1,"value":0},
   {"id":"t3","label":"Durability","kind":"range","min":0,"max":4,"step":1,"value":0},
   {"id":"t4","label":"Fewer parts","kind":"range","min":0,"max":4,"step":1,"value":0}],
  "views":["model","anim","sheet","refit"],"anim_mpp":0.15},
 {"id":"accumulator","name":"Accumulator","about":"The swarm's energy converter: a strider with a reactor slung under it, a receiving bay for fuel, an export bay for charged cells, and stacks that change with its device. Its numbers are [accumulator] in data/machines.toml; the default body seed is the game's (design 1 is the one that lands).",
  "controls":[
   {"id":"seed","label":"Body seed","kind":"seed","value":2898652880},
   {"id":"design","label":"Design","kind":"designs"},
   {"id":"tier","label":"Device","kind":"select","options":[["0","0 furnace"],["1","1 fission"],["2","2 fusion"],["3","3 antimatter"],["4","4 black hole"]],"value":"0"}],
  "views":["model","anim","sheet","refit"],"anim_mpp":0.6,
  "sheet_cols":5,"sheet_col":"tier","sheet_min_mpp":0.4,
  "sheet_title":"Sprite sheet: seven turns (rows, 45 degrees one way to 45 the other) by the five devices (columns), standing; the game draws the turn accumulator.yaw sets",
  "refit_title":"Refit: from the device one lower to the device set above (couriers coming down, the old stacks taken down, the new built, done); chassis and reactor only"},
 {"id":"ship","name":"Energy storage ship","about":"A mechanical beetle cruising over the swarm, its abdomen's tanks holding the reserve as layered fluid (one cosmetic a frame).",
  "controls":[
   {"id":"seed","label":"Ship number","kind":"seed","value":0}],
  "views":["anim"],"anim_mpp":0.5}
]"#;

/// A unit's block model as JSON for the 3D view.
fn model_for_unit(unit: &str, q: &str, seed: u64, k: usize, fill: f32) -> String {
    match unit {
        "accumulator" => acc_model_json(seed, k, query(q, "tier").and_then(|v| v.parse().ok()).unwrap_or(0u8).min(4)),
        _ => model_json(seed, k, fill, query_tiers(q)),
    }
}

/// When the viewer's window last said it was open (ms since the viewer
/// started; 0: not yet).
static ALIVE_MS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The viewer as a program of its own (Benjamin, 17 Dec: "can we just turn the
/// viewer into a standalone exe? I keep opening the web page and forgetting to
/// close the window"): the page in a window of its own (Edge or Chrome as an
/// app: no tabs, no address bar), and the viewer gone a few seconds after that
/// window closes. Already running: just another window onto it.
fn app(port: u16) {
    let url = format!("http://127.0.0.1:{port}/");
    let listener = std::net::TcpListener::bind(("127.0.0.1", port));
    open_window(&url);
    let Ok(listener) = listener else { return };
    let started = std::time::Instant::now();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(500));
        let now = started.elapsed().as_millis() as u64;
        let last = ALIVE_MS.load(std::sync::atomic::Ordering::Relaxed);
        // (Its window closed: no word from it for 8 s; or none ever came.)
        if (last > 0 && now > last + 8_000) || (last == 0 && now > 120_000) {
            std::process::exit(0);
        }
    });
    serve_on(listener, Some(started));
}

/// The page in a window of its own.
fn open_window(url: &str) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let profile = root.join("out").join("viewer-window");
    let _ = std::fs::create_dir_all(&profile);
    for exe in [r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe", r"C:\Program Files\Microsoft\Edge\Application\msedge.exe", r"C:\Program Files\Google\Chrome\Application\chrome.exe"] {
        if std::path::Path::new(exe).exists() {
            let ok = std::process::Command::new(exe)
                .arg(format!("--app={url}"))
                .arg(format!("--user-data-dir={}", profile.display()))
                .arg("--window-size=1700,1050")
                .arg("--no-first-run")
                .arg("--no-default-browser-check")
                .spawn()
                .is_ok();
            if ok {
                return;
            }
        }
    }
    let _ = std::process::Command::new("cmd").args(["/C", "start", "", url]).spawn();
}

fn serve(port: u16) {
    let listener = match std::net::TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("can't open the previewer on port {port}: {e} (is it already running?)");
            return;
        }
    };
    serve_on(listener, None);
}

fn serve_on(listener: std::net::TcpListener, started: Option<std::time::Instant>) {
    use std::io::{Read, Write};
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    println!("The 3D previewer is at http://127.0.0.1:{port}/ (this computer only). Close this window to stop.");
    for stream in listener.incoming() {
        let Ok(mut st) = stream else { continue };
        let mut buf = vec![0u8; 16384];
        let mut n = 0;
        while n < buf.len() {
            match st.read(&mut buf[n..]) {
                Ok(0) => break,
                Ok(m) => {
                    n += m;
                    if buf[..n].windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
        let req = String::from_utf8_lossy(&buf[..n]).into_owned();
        let target = req.split_whitespace().nth(1).unwrap_or("/").to_string();
        let (path, q) = target.split_once('?').unwrap_or((&target, ""));
        let seed: u64 = query(q, "seed").and_then(|v| v.parse().ok()).unwrap_or(77001);
        let k: usize = query(q, "design").and_then(|v| v.parse().ok()).unwrap_or(0);
        let fill: f32 = query(q, "fill").and_then(|v| v.parse().ok()).unwrap_or(0.5);
        let mpp: f64 = query(q, "mpp").and_then(|v| v.parse().ok()).unwrap_or(0.12f64).clamp(0.03, 2.0);
        let (status, kind, body): (&str, &str, Vec<u8>) = match path {
            "/" => ("200 OK", "text/html; charset=utf-8", PREVIEWER.as_bytes().to_vec()),
            "/model" => {
                request_numbers(q);
                let t0 = std::time::Instant::now();
                let unit = query(q, "unit").unwrap_or_else(|| "hauler".into());
                let j = model_for_unit(&unit, q, seed, k, fill);
                println!("model: seed {seed}, design {k}, in {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
                ("200 OK", "application/json", j.into_bytes())
            }
            "/refit.png" => {
                request_numbers(q);
                if query(q, "unit").as_deref() == Some("accumulator") {
                    let to = query(q, "tier").and_then(|v| v.parse().ok()).unwrap_or(1u8).clamp(1, 4);
                    ("200 OK", "image/png", acc_refit_png(seed, k, mpp, to - 1, to))
                } else {
                    let to = query_tiers(q);
                    let from = to.map(|t| t.saturating_sub(1));
                    ("200 OK", "image/png", refit_png(seed, k, fill, mpp, from, to))
                }
            }
            "/units" => ("200 OK", "application/json", UNITS.as_bytes().to_vec()),
            "/alive" => {
                if let Some(s) = started {
                    ALIVE_MS.store((s.elapsed().as_millis() as u64).max(1), std::sync::atomic::Ordering::Relaxed);
                }
                ("200 OK", "text/plain", b"ok".to_vec())
            }
            "/anim.png" => {
                request_numbers(q);
                let unit = query(q, "unit").unwrap_or_else(|| "accumulator".into());
                let tier = query(q, "tier").and_then(|v| v.parse().ok()).unwrap_or(0u8).min(4);
                let frames = query(q, "frames").and_then(|v| v.parse().ok()).unwrap_or(32usize);
                let (png, _fw) = anim_png(&unit, seed, k, tier, frames, mpp, query_tiers(q));
                ("200 OK", "image/png", png)
            }
            "/frame.png" => {
                // One frame of its walk at `t` s (the live view: the page
                // asks for frames as fast as they come, on its own clock).
                request_numbers(q);
                // (`gt`, the game time: the page adds its own `t` to every
                // request, the clock's milliseconds, to keep it uncached.)
                let tier = query(q, "tier").and_then(|v| v.parse().ok()).unwrap_or(0u8).min(4);
                let t: f64 = query(q, "gt").and_then(|v| v.parse().ok()).unwrap_or(0.0f64).max(0.0);
                let cv = live_frame(seed, k, tier, t, mpp);
                ("200 OK", "image/png", cv.png())
            }
            "/record" => {
                // A recording: the walk from `gt` for `secs`, `fps` frames a
                // second, each an exact step of game time (smooth however
                // long a frame takes to draw), saved as full-size frames and
                // an animated GIF in out/viewer-recordings/.
                request_numbers(q);
                let tier = query(q, "tier").and_then(|v| v.parse().ok()).unwrap_or(0u8).min(4);
                let t0: f64 = query(q, "gt").and_then(|v| v.parse().ok()).unwrap_or(0.0f64).max(0.0);
                let secs: f64 = query(q, "secs").and_then(|v| v.parse().ok()).unwrap_or(10.0f64).clamp(1.0, 60.0);
                let fps: f64 = query(q, "fps").and_then(|v| v.parse().ok()).unwrap_or(20.0f64).clamp(5.0, 30.0);
                let speed: f64 = query(q, "speed").and_then(|v| v.parse().ok()).unwrap_or(1.0f64).clamp(0.25, 10.0);
                let j = if query(q, "unit").as_deref() == Some("accumulator") { record_game(tier, t0, secs, fps, speed, mpp) } else { record(seed, k, tier, t0, secs, fps, speed, mpp) };
                ("200 OK", "application/json", j.into_bytes())
            }
            "/watch" => {
                // The real game, on the live planet's body, with the device
                // asked for, the camera on the Accumulator.
                let tier = query(q, "tier").and_then(|v| v.parse().ok()).unwrap_or(0u8).min(4);
                let msg = match game_exe() {
                    Some(exe) => match std::process::Command::new(exe).current_dir(game_dir()).env("DFT_ACC_TIER", tier.to_string()).env("DFT_TOP_START", "1").env("DFT_LOOK_ACC", format!("{mpp}")).args(["--body", LIVE_BODY, "--size", "1280x720"]).spawn() {
                        Ok(_) => "the game is starting in its own window".to_string(),
                        Err(e) => format!("couldn't start the game: {e}"),
                    },
                    None => "the game isn't built: run machine-viewer.bat again".to_string(),
                };
                ("200 OK", "text/plain", msg.into_bytes())
            }
            "/recording.gif" => {
                let name = query(q, "name").unwrap_or_default();
                let ok = !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
                let path = recordings_dir().join(format!("{name}.gif"));
                match std::fs::read(&path) {
                    Ok(b) if ok => ("200 OK", "image/gif", b),
                    _ => ("404 Not Found", "text/plain", b"no such recording".to_vec()),
                }
            }
            "/sheet.png" => {
                request_numbers(q);
                if query(q, "unit").as_deref() == Some("accumulator") {
                    ("200 OK", "image/png", acc_sheet_png(seed, k, mpp))
                } else {
                    ("200 OK", "image/png", sheet_png(seed, k, fill, mpp, query_tiers(q)))
                }
            }
            _ => ("404 Not Found", "text/plain", b"not here".to_vec()),
        };
        let head = format!("HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len());
        let _ = st.write_all(head.as_bytes());
        let _ = st.write_all(&body);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--app") {
        app(std::env::var("DFT_PREVIEW_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8765));
        return;
    }
    if args.iter().any(|a| a == "--serve") {
        serve(std::env::var("DFT_PREVIEW_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8765));
        return;
    }
    let get = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned();
    let has = |k: &str| args.iter().any(|a| a == k);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = get("--out").map(PathBuf::from).unwrap_or_else(|| root.join("out").join("machines"));
    let seed: u64 = get("--seed").and_then(|s| s.parse().ok()).unwrap_or(77001);
    let set = get("--set").unwrap_or_default();
    machines::set_overrides(&set);
    if has("--params") {
        for (k, v) in machines::params().all() {
            println!("{k} = {v}");
        }
        return;
    }
    std::fs::create_dir_all(&out).ok();
    // (--ships FILE: the energy storage ships, every cosmetic (four a row), at --mpp (default
    // 0.5), DFT_SHIP_SEGS segments growing to 9, holding every kind of cell (or
    // DFT_SHIP_LAYERS), --t seconds after a turn; no window.)
    if let Some(file) = get("--ships") {
        let mpp: f64 = get("--mpp").and_then(|s| s.parse().ok()).unwrap_or(0.5);
        let t: f64 = get("--t").and_then(|s| s.parse().ok()).unwrap_or(2.0);
        let segs = std::env::var("DFT_SHIP_SEGS").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(6).clamp(2, 9);
        let layers: Vec<f64> = std::env::var("DFT_SHIP_LAYERS").ok().map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).filter(|v: &Vec<f64>| v.len() == 5).unwrap_or(vec![0.12, 0.14, 0.12, 0.1, 0.08]);
        let l5 = [layers[0], layers[1], layers[2], layers[3], layers[4]];
        let fill: f64 = l5.iter().sum();
        let n = eships::KIT_NAMES.len();
        let len = (0..n).map(|i| eships::length(seed, segs, 9, i)).fold(0.0f32, f32::max) as f64;
        let (fw, fh) = (((len * 1.1) / mpp).ceil() as usize, ((len * 0.5) / mpp).ceil() as usize);
        let cols = 4;
        let rows = n.div_ceil(cols);
        let mut cv = Canvas::new(fw * cols, fh * rows);
        let scr = Screen { mpp, w: 2.0, h: 2.0 };
        for i in 0..n {
            let look = eships::Look { layers: l5, fill, best_kind: (0..5).rev().find(|&k| l5[k] > 0.0).unwrap_or(0) as u8, top_kind: (0..5).find(|&k| l5[k] > 0.0).unwrap_or(0) as u8, level: 4, inflow: true, outflow: true, lc: LC, lamp: 0.85, grav: (0.0, -1.0), roll: 0.0, bloom: None, show: eships::Show::TODAY, sway: 0.0 };
            let (mut pos, mut col) = (Vec::new(), Vec::new());
            eships::draw_still(&scr, Vec2::ZERO, seed + i as u64, segs, 9, i, &look, t, None, &mut pos, &mut col);
            cv.quads(((i % cols) * fw + fw / 2) as f32, ((i / cols) * fh + fh / 2) as f32, &pos, &col);
        }
        std::fs::write(&file, cv.png()).ok();
        return;
    }
    // (--acc-designs FILE: the five devices (rows) by six designs (columns), standing, at
    // --mpp (default 1), for judging seed variety; no window.)
    if let Some(file) = get("--acc-designs") {
        let mpp: f64 = get("--mpp").and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let yaw = machines::params().geti("accumulator.yaw");
        let fw = ((energy_art::acc_len() + 140.0) / mpp).ceil() as usize;
        let fh = ((energy_art::acc_frame_h() + 40.0) / mpp).ceil() as usize;
        let mut cv = Canvas::new(fw * 6, fh * 5);
        for tier in 0..5u8 {
            for k in 0..6usize {
                let (cx, cy) = ((k * fw + fw / 2) as f32, (tier as usize * fh) as f32 + fh as f32 * 0.62);
                acc_still(&mut cv, cx, cy, k * fw, (k + 1) * fw, (tier as usize + 1) * fh, mpp, seed, k, tier, yaw);
            }
            cv.rule((tier as usize + 1) * fh - 1);
        }
        std::fs::write(&file, cv.png()).ok();
        return;
    }
    let t0 = std::time::Instant::now();
    draw_all(&out, seed);
    println!("drew {} in {:.0} ms", out.display(), t0.elapsed().as_secs_f64() * 1000.0);
    if has("--watch") {
        let file = root.join("data").join("machines.toml");
        let stamp = || std::fs::metadata(&file).and_then(|m| m.modified()).ok();
        let mut last = stamp();
        loop {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let now = stamp();
            if now != last {
                last = now;
                machines::set_overrides(&set);
                let t0 = std::time::Instant::now();
                draw_all(&out, seed);
                println!("data/machines.toml changed: drew again in {:.0} ms", t0.elapsed().as_secs_f64() * 1000.0);
            }
        }
    }
    let _ = (B::Lamp, Metal::Dark);
}
