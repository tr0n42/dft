//! The trip at light speed (Benjamin, 23 Dec 2026: "The swarm then returns in fast forward back
//! home, with the stardate ... counting up until the swarm reaches home ... No matter what, the
//! trip should take about 8 seconds"). Drawn to the art director's T1-T5
//! (docs/art-direction/2026-12-23-home-base/direction.md):
//! - T1 the home sky (galaxy.rs's panorama) in aberration: as the swarm comes up to speed the sky
//!   crowds toward the heading, ahead brighter and bluer, behind dark; deeper the higher the warp.
//!   It eases in and out. No streaks.
//! - T2 the swarm's arc, a dark silhouette against the crowded light, its glints out.
//! - T3 homeward, the pulse first: the share of the arc's blocks the pulse burns flash PLASMA and
//!   fall away.
//! - T4 the stardate on a split-flap board that runs fast and slows to the arrival date.
//! - T5 the route, a dotted thread with the swarm a bead on it, and the distance.
//! The trip comes in over the world block by block, and goes out into the city (home) or the
//! target's body (out).
use crate::campaign::Campaign;
use crate::home::HomeArt;
use bevy_egui::egui::{self, Color32, Rect, pos2, vec2};

/// The trip's picture, in blocks.
pub const BW: usize = crate::home::CW;
pub const BH: usize = crate::home::CH;

fn c32(c: [f32; 3]) -> Color32 {
    Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8)
}

const BAYER: [[f64; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];

/// A colour (linear) stepped and dithered as the sky is (galaxy.rs `stepped`).
fn stepped(c: [f64; 3], x: usize, y: usize, levels: f64) -> [u8; 3] {
    let th = (BAYER[y % 4][x % 4] + 0.5) / 16.0;
    let q = |v: f64| -> u8 {
        let v = v.clamp(0.0, 1.0).powf(1.0 / 2.2) * levels;
        let k = v.floor() + if v.fract() > th { 1.0 } else { 0.0 };
        ((k / levels).min(1.0).powf(2.2) * 255.0) as u8
    };
    [q(c[0]), q(c[1]), q(c[2])]
}

fn lin(v: u8) -> f64 {
    (v as f64 / 255.0).powf(2.2)
}

/// The sky seen moving at `beta` toward the panorama's texel `ahead`, its optical middle at
/// (cx, cy) of the picture, into `out` (RGBA, BW x BH). A block revealed only where `mask(x, y)`.
#[allow(clippy::too_many_arguments)]
pub fn aberrated(sky: &[u8], spot: &crate::galaxy::Spot, ahead: (f64, f64), beta: f64, cx: f64, cy: f64, out: &mut [u8], mask: &(dyn Fn(usize, usize) -> bool + Sync)) {
    let f = spot.dir(ahead.0, ahead.1);
    let any = if f[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
    let cross = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let norm = |a: [f64; 3]| {
        let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-12);
        [a[0] / l, a[1] / l, a[2] / l]
    };
    let r = norm(cross(f, any));
    let u = cross(r, f);
    let tan = (55f64).to_radians().tan();
    let gamma = 1.0 / (1.0 - beta * beta).max(1e-6).sqrt();
    let (w, h) = (crate::galaxy::W as i64, crate::galaxy::H as i64);
    // (Rows over the game's threads: one thread took 15 ms a frame.)
    use rayon::prelude::*;
    out.par_chunks_mut(BW * 4).enumerate().for_each(|(y, row)| {
        for x in 0..BW {
            let i = x * 4;
            if !mask(x, y) {
                row[i + 3] = 0;
                continue;
            }
            let sx = (x as f64 + 0.5) / BW as f64 - cx;
            let sy = cy - (y as f64 + 0.5) / BH as f64;
            let px = sx * 2.0 * tan;
            let py = sy * 2.0 * tan * BH as f64 / BW as f64;
            // The direction seen (from the heading: angle th1) ...
            let d = norm([f[0] + r[0] * px + u[0] * py, f[1] + r[1] * px + u[1] * py, f[2] + r[2] * px + u[2] * py]);
            let c1 = (d[0] * f[0] + d[1] * f[1] + d[2] * f[2]).clamp(-1.0, 1.0);
            // ... came from farther round (aberration: cos th = (cos th' - b) / (1 - b cos th')).
            let c0 = ((c1 - beta) / (1.0 - beta * c1)).clamp(-1.0, 1.0);
            let side = norm([d[0] - f[0] * c1, d[1] - f[1] * c1, d[2] - f[2] * c1]);
            let s0 = (1.0 - c0 * c0).max(0.0).sqrt();
            let src = [f[0] * c0 + side[0] * s0, f[1] * c0 + side[1] * s0, f[2] * c0 + side[2] * s0];
            let (ti, tj) = spot.texel(src);
            let ti = (ti as i64).rem_euclid(w);
            let tj = (tj as i64).clamp(0, h - 1);
            let k = ((tj * w + ti) * 4) as usize;
            let (rr, gg, bb) = (lin(sky[k]), lin(sky[k + 1]), lin(sky[k + 2]));
            // Doppler: brighter and bluer ahead, darker and redder behind.
            let dop = (1.0 / (gamma * (1.0 - beta * c0)).max(1e-3)).clamp(0.05, 6.0);
            let gain = dop.powf(1.6);
            let blue = ((dop - 1.0) / 4.0).clamp(0.0, 1.0);
            let red = ((1.0 - dop) * 1.2).clamp(0.0, 1.0);
            let c = [
                (rr * (1.0 - 0.5 * blue) + gg * 0.2 * red) * gain,
                (gg * (1.0 - 0.2 * blue) * (1.0 - 0.5 * red)) * gain,
                (bb + (rr + gg) * 0.35 * blue) * (1.0 - 0.7 * red) * gain,
            ];
            let px = stepped(c, x, y, 10.0);
            row[i..i + 3].copy_from_slice(&px);
            row[i + 3] = 255;
        }
    });
}

/// How far the board's stardate has got at u (0..1): a steady count, slowing over its last stretch
/// (T4: it slows over the last second and stops on the arrival date).
fn ease_board(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    if u < 0.85 {
        u / 0.85 * 0.93
    } else {
        let v = (u - 0.85) / 0.15;
        0.93 + 0.07 * (1.0 - (1.0 - v) * (1.0 - v))
    }
}

/// Speed through the trip: up over 1.2 s, held, down over the last 1.2 s; at its most by warp.
fn beta_at(t: f64, dur: f64, warp: f64) -> f64 {
    let most = 1.0 - 0.16 / warp.max(1.0).powf(1.5);
    // (The crush begins after the pulse, at 1.3 s: the art director's A2.)
    let up = ((t - 1.3) / 1.2).clamp(0.0, 1.0);
    let down = ((dur - t) / 1.2).clamp(0.0, 1.0);
    let e = |x: f64| x * x * (3.0 - 2.0 * x);
    most * e(up.min(down))
}

/// A block's place in the reveal order (0..1), the same every frame: random.
pub fn reveal_order(x: usize, y: usize, salt: u64) -> f64 {
    dft_sim::noise::unit(dft_sim::noise::hash(salt, x as i64, y as i64, 0x7E1))
}

/// Where the knot is on the picture (blocks).
pub const KNOT: (f64, f64) = (0.6, 0.45);

/// A wipe out from the knot (0..1 at the farthest corner), a little ragged: what comes in or goes
/// out, block by block, from the middle of the trip's picture outward (the art critic, 23 Dec: a
/// random dissolve reads as static).
pub fn wipe(x: usize, y: usize, salt: u64) -> f64 {
    let dx = x as f64 / BW as f64 - KNOT.0;
    let dy = (y as f64 / BH as f64 - KNOT.1) * BH as f64 / BW as f64;
    let d = (dx * dx + dy * dy).sqrt() / 0.68;
    (d * 0.8 + reveal_order(x, y, salt) * 0.2).min(1.0)
}

/// The trip, over everything.
pub fn draw(ctx: &egui::Context, c: &mut Campaign, art: &mut HomeArt, now: f64) {
    let Some(t) = c.trip.clone() else { return };
    let spec = c.spec.clone().unwrap();
    let dur = spec.trip_s;
    let mut el = (now - t.t0).max(0.0);
    // (Out: held short of the landing while the body is still being built.)
    if !t.home && !c.body_ready {
        el = el.min(dur - 0.61);
    }
    let screen = ctx.content_rect();
    let sky = c.sky.lock().unwrap().clone();
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("campaign-trip"));
    let painter = ctx.layer_painter(layer);
    // Swallow the pointer while the trip runs.
    egui::Area::new(egui::Id::new("campaign-trip-area")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        ui.allocate_rect(screen, egui::Sense::click_and_drag());
    });
    let (cx, cy) = KNOT;
    let beta = beta_at(el, dur, t.trip.warp);
    // The pulse goes off first (0.15 s) and its ring wipes the world (or the city) away; the city or
    // the new world comes in the same way at the end.
    // The art director's A2: the sky comes in by 0.6 s; the arc's glints go out tail to head from
    // 0.6 to 0.9 s; at 0.9 s the arc goes white for one frame and the pulse fires: a ragged fan
    // behind it and its burnt share flung back as scrap; the sky crushes from 1.3 s.
    let p0 = 0.9;
    let come_in = (el / 0.6).clamp(0.0, 1.0);
    let glints_out = ((el - 0.6) / 0.3).clamp(0.0, 1.0);
    let go_out = ((el - (dur - 1.2)) / 1.2).clamp(0.0, 1.0);
    let land = if t.home { 0.0 } else { ((el - (dur - 0.6)) / 0.6).clamp(0.0, 1.0) };
    if let Some(sky) = &sky {
        let key = ((beta * 1000.0).round() as u64) ^ (((come_in * 64.0) as u64) << 12) ^ (((go_out * 64.0) as u64) << 20) ^ (((land * 64.0) as u64) << 28) ^ (t.trip_salt << 36);
        if art.trip_key != Some(key) || art.trip_tex.is_none() {
            art.trip_key = Some(key);
            let g = crate::galaxy::Galaxy::new(crate::galaxy::HOME_GALAXY);
            let spot = crate::galaxy::Spot::for_body(&g, c.master.seed);
            let base = crate::galaxy::view_start(crate::galaxy::HOME_GALAXY, c.master.seed);
            // (Each trip's own heading: the body it is going to or coming from.)
            let hu = |k: i64| dft_sim::noise::unit(dft_sim::noise::hash(t.trip_salt, k, 0, 0x4EAD)) - 0.5;
            let w = crate::galaxy::W as f64;
            let ahead = ((base.0 + hu(1) * w * 0.3 + if t.home { 0.0 } else { w * 0.5 }).rem_euclid(w), (base.1 + hu(2) * crate::galaxy::H as f64 * 0.12).clamp(40.0, crate::galaxy::H as f64 - 40.0));
            art.trip_px.resize(BW * BH * 4, 0);
            let mask = |x: usize, y: usize| wipe(x, y, 1) < come_in * 1.05 && (if t.home { wipe(x, y, 2) >= go_out * 1.05 } else { wipe(x, y, 2) >= land * 1.05 });
            let t_ab = std::time::Instant::now();
            aberrated(sky, &spot, ahead, beta, cx, cy, &mut art.trip_px, &mask);
            // (DFT_TRIPDBG=1: what the sky's remap costs a frame.)
            if dft_sim::flag!("DFT_TRIPDBG") {
                eprintln!("trip sky {:.2} ms", t_ab.elapsed().as_secs_f64() * 1000.0);
            }
            let img = egui::ColorImage::from_rgba_unmultiplied([BW, BH], &art.trip_px);
            match &mut art.trip_tex {
                Some(tex) => tex.set(img, egui::TextureOptions::NEAREST),
                None => art.trip_tex = Some(ctx.load_texture("campaign-trip", img, egui::TextureOptions::NEAREST)),
            }
        }
    }
    let (rect, px) = crate::home::placement(screen);
    if let Some(tex) = &art.trip_tex {
        painter.image(tex.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    let block = |bx: f32, by: f32| -> Rect { Rect::from_min_size(pos2(rect.min.x + bx.round() * px, rect.min.y + by.round() * px), vec2(px, px)) };
    // Homeward, at the end: the city comes in from the knot outward.
    if t.home && go_out > 0.0 {
        crate::home::city_reveal(ctx, c, art, now, go_out);
    }
    // T2/T3: the arc against the knot, sized by what it carries, wearing a little of it.
    let kg = (t.trip.arrive_kg + if t.home { t.trip.pulse_kg } else { 0.0 }).max(1.0);
    let size = (0.75 + 0.12 * (kg / 1e8).max(1e-3).log10()).clamp(0.6, 1.6) as f32;
    let arc_cx = cx as f32 * BW as f32;
    let mut arc_cy = cy as f32 * BH as f32 + BW as f32 / 40.0;
    let arc_r = BW as f32 / 13.0 * size;
    // (Home: at the end the arc climbs up and off to the left, under the band, where the city's
    // homecoming takes it in: home.rs.)
    let mut arc_cx = arc_cx;
    if t.home && go_out > 0.0 {
        let band = BH as f32 * 0.22;
        let g2 = (go_out * go_out) as f32;
        arc_cy -= g2 * (arc_cy - band);
        arc_cx -= g2 * (arc_cx + arc_r * 3.0);
    }
    let pulse_u = ((el - p0) / 1.5).clamp(0.0, 1.0);
    let white = el >= p0 && el - p0 < 0.034;
    let n = (arc_r * 2.6) as usize;
    for k in 0..n {
        let a = std::f32::consts::PI * (0.12 + 0.76 * k as f32 / (n - 1).max(1) as f32);
        for layer in 0..3 {
            let rr = arc_r + layer as f32;
            let (bx, by) = (arc_cx + a.cos() * rr, arc_cy - a.sin() * rr * 0.55);
            let h = reveal_order(k, layer, 9 ^ t.trip_salt);
            if white {
                painter.rect_filled(block(bx, by), 0.0, c32(crate::energy_art::PLASMA.0[0]));
                continue;
            }
            // (The pulse's own share of the arc goes as scrap: below.)
            let burnt = h < t.trip.pulse_share;
            if burnt && el >= p0 {
                continue;
            }
            // Its glints, going out tail to head before the pulse (the energy spent).
            if h > 0.9 && (k as f64 / n as f64) > glints_out {
                let g = if h > 0.95 { crate::parts::VERDI[1] } else { crate::parts::BRASS[2] };
                painter.rect_filled(block(bx, by), 0.0, c32(g));
                continue;
            }
            if t.home && go_out > 0.0 && reveal_order(k, layer, 5) < go_out * go_out {
                continue;
            }
            let wears = !t.mix.is_empty() && h > 0.72;
            let col = if wears {
                let m = t.mix[(h * 97.0) as usize % t.mix.len()];
                Color32::from_rgb((m[0] as f32 * 0.45) as u8, (m[1] as f32 * 0.45) as u8, (m[2] as f32 * 0.45) as u8)
            } else {
                let shade = 14 + (h * 10.0) as u8;
                Color32::from_rgb(shade, shade, shade + 4)
            };
            painter.rect_filled(block(bx, by), 0.0, col);
        }
    }
    // The fan: a ragged rear fan of PLASMA chunks behind the arc (away from the knot, 70 degrees),
    // reaching twice the arc's width in 0.4 s and going dark chunk by chunk. Never a closed ring.
    let fan_u = ((el - p0) / 0.4).clamp(0.0, 1.0);
    if el >= p0 && el - p0 < 0.9 {
        let plasma = crate::energy_art::PLASMA.0;
        for ch in 0..70 {
            let a = (-90.0 + (reveal_order(ch, 1, 31) as f32 - 0.5) * 70.0).to_radians();
            let reach = (0.35 + 0.65 * reveal_order(ch, 2, 31) as f32) * arc_r * 4.0 * fan_u as f32;
            let dies = 0.25 + 0.65 * reveal_order(ch, 3, 31);
            if el - p0 > dies {
                continue;
            }
            let front = reveal_order(ch, 2, 31) > 0.6;
            let step = if front { 1 + (reveal_order(ch, 4, 31) * 3.0) as usize } else { 4 + (reveal_order(ch, 4, 31) * 2.0) as usize };
            let col = c32(plasma[step.min(plasma.len() - 1)]);
            let (fx0, fy0) = (arc_cx + a.cos() * reach, arc_cy - arc_r * 0.2 - a.sin() * reach * 0.6);
            let len = 2 + (reveal_order(ch, 5, 31) * 3.0) as i32;
            for q in 0..len {
                painter.rect_filled(block(fx0 + a.cos() * q as f32, fy0 - a.sin() * q as f32 * 0.6), 0.0, col);
            }
        }
    }
    // The scrap: the burnt share of the arc flung back, pieces in its own colours with FIRE leading
    // edges, gone by 1.5 s.
    if el >= p0 && pulse_u < 1.0 {
        let pieces = (20.0 + 600.0 * t.trip.pulse_share).min(80.0) as usize;
        let fire = crate::energy_art::FIRE.0;
        for pc in 0..pieces {
            let a0 = std::f32::consts::PI * (0.12 + 0.76 * reveal_order(pc, 6, 41) as f32);
            let (sx, sy) = (arc_cx + a0.cos() * arc_r, arc_cy - a0.sin() * arc_r * 0.55);
            let ang = (-90.0 + (reveal_order(pc, 7, 41) as f32 - 0.5) * 120.0).to_radians();
            let v = arc_r * (1.5 + 2.5 * reveal_order(pc, 8, 41) as f32);
            let u = pulse_u as f32;
            let (x, y) = (sx + ang.cos() * v * u, sy - ang.sin() * v * u * 0.6 + 10.0 * u * u);
            let body = if !t.mix.is_empty() && reveal_order(pc, 9, 41) > 0.5 { let m = t.mix[pc % t.mix.len()]; Color32::from_rgb(m[0] / 2, m[1] / 2, m[2] / 2) } else { Color32::from_rgb(26, 26, 30) };
            let edge = c32(fire[(3 + (u * 3.0) as usize).min(fire.len() - 1)]);
            painter.rect_filled(block(x, y), 0.0, if u < 0.6 { edge } else { body });
            if reveal_order(pc, 10, 41) > 0.5 {
                painter.rect_filled(block(x - ang.cos(), y + ang.sin() * 0.6), 0.0, body);
            }
        }
    }
    if land > 0.0 {
        return;
    }
    // T4: the board, counting from the trip's start to its end.
    let span = dur - 1.6;
    let tick = (el * 12.0).floor() / 12.0;
    let ub = ease_board((tick - 0.3) / span);
    let day = t.trip.from_day + (t.trip.to_day - t.trip.from_day) * ub;
    let (y, d, h) = c.master.date_at(day);
    let board = format!("{y}  {d:03}  {h:02}");
    // (The board a twelfth of a second ago: only the flaps that changed fall.)
    let ub_prev = ease_board((tick - 1.0 / 12.0 - 0.3) / span);
    let (py, pd, ph) = c.master.date_at(t.trip.from_day + (t.trip.to_day - t.trip.from_day) * ub_prev);
    let prev: Vec<char> = format!("{py}  {pd:03}  {ph:02}").chars().collect();
    let bpx = px.max(2.0);
    let fpx = bpx * 2.0;
    let chars: Vec<char> = board.chars().collect();
    let cw = 6.0 * fpx;
    let total_w = chars.len() as f32 * (cw + fpx);
    let top = pos2((screen.center().x - total_w / 2.0).round(), (screen.min.y + screen.height() * 0.12).round());
    let oil = crate::parts::OIL;
    let since = el - tick;
    for (i, ch) in chars.iter().enumerate() {
        let x0 = top.x + i as f32 * (cw + fpx);
        if *ch == ' ' {
            continue;
        }
        let flap = Rect::from_min_size(pos2(x0, top.y), vec2(cw, 11.0 * fpx));
        painter.rect_filled(flap, 0.0, c32(oil[0]));
        painter.rect_filled(Rect::from_min_size(pos2(x0, top.y + 5.0 * fpx), vec2(cw, fpx * 0.5)), 0.0, c32(oil[1]));
        crate::blockfont::text(&painter, pos2(x0 + cw / 2.0, top.y + 2.0 * fpx), egui::Align2::CENTER_TOP, &ch.to_string(), fpx, Color32::from_rgb(214, 206, 188), None);
        // A flap falling (3 steps) in the twelfth of a second its character changed.
        if since < 1.0 / 12.0 && prev.get(i) != Some(ch) {
            let step = (since * 36.0).floor() as f32;
            painter.rect_filled(Rect::from_min_size(pos2(x0, top.y + step * 3.0 * fpx), vec2(cw, fpx * 2.0)), 0.0, c32(oil[1]));
        }
    }
    let label = Color32::from_rgb(120, 116, 108);
    crate::blockfont::text(&painter, pos2(top.x, top.y - 3.0 * bpx), egui::Align2::LEFT_BOTTOM, "YEAR", bpx, label, None);
    crate::blockfont::text(&painter, pos2(top.x + 6.0 * (cw + fpx), top.y - 3.0 * bpx), egui::Align2::LEFT_BOTTOM, "DAY", bpx, label, None);
    crate::blockfont::text(&painter, pos2(top.x + 11.0 * (cw + fpx), top.y - 3.0 * bpx), egui::Align2::LEFT_BOTTOM, "HOUR", bpx, label, None);
    let dim = Color32::from_rgb(150, 144, 132);
    if el < dur - 1.2 {
        let s = if t.home {
            format!("PULSE  {:.0}% OF THE HAUL  {} BURNT  ALL ENERGY", t.trip.pulse_share * 100.0, mass(t.trip.pulse_kg))
        } else {
            format!("STARTER SWARM  {}  PULSE {}", mass(t.trip.arrive_kg), mass(t.trip.pulse_kg))
        };
        crate::blockfont::text(&painter, pos2(screen.center().x, top.y + 14.0 * fpx), egui::Align2::CENTER_TOP, &s, bpx, dim, None);
    }
    // T5: the route.
    let ry = (screen.max.y - screen.height() * 0.1).round();
    let (rx0, rx1) = (screen.min.x + screen.width() * 0.2, screen.max.x - screen.width() * 0.2);
    let dots = 48;
    for k in (0..=dots).step_by(2) {
        let x = rx0 + (rx1 - rx0) * k as f32 / dots as f32;
        painter.rect_filled(Rect::from_center_size(pos2(x.round(), ry), vec2(bpx, bpx)), 0.0, Color32::from_rgb(70, 68, 66));
    }
    let bead = rx0 + (rx1 - rx0) * ub as f32;
    painter.rect_filled(Rect::from_center_size(pos2(bead.round(), ry), vec2(bpx * 3.0, bpx * 3.0)), 0.0, Color32::from_rgb(196, 170, 100));
    crate::blockfont::text(&painter, pos2(rx0 - 3.0 * bpx, ry), egui::Align2::RIGHT_CENTER, &t.from, bpx, dim, None);
    crate::blockfont::text(&painter, pos2(rx1 + 3.0 * bpx, ry), egui::Align2::LEFT_CENTER, &t.to, bpx, dim, None);
    let left = t.trip.ly * (1.0 - ub);
    crate::blockfont::text(&painter, pos2((rx0 + rx1) / 2.0, ry + 4.0 * bpx), egui::Align2::CENTER_TOP, &format!("{left:.3} LY   WARP {:.2}", t.trip.warp), bpx, dim, None);
    // Outward, at the end: the body ahead, growing to its size in the world, then the world.
    if !t.home {
        crate::home::target_arrival(&painter, art, rect, px, el, dur);
    }
}

pub fn mass(kg: f64) -> String {
    if kg >= 1e9 {
        format!("{:.2} MT", kg / 1e9)
    } else if kg >= 1e6 {
        format!("{:.1} KT", kg / 1e6)
    } else {
        format!("{:.0} T", kg / 1e3)
    }
}

