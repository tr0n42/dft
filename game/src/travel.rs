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
use crate::campaign::{Campaign, TripShow};
use crate::home::HomeArt;
use bevy_egui::egui::{self, Color32, Pos2, Rect, pos2, vec2};

/// The trip's picture, in blocks.
pub const BW: usize = 384;
pub const BH: usize = 216;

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
pub fn aberrated(sky: &[u8], spot: &crate::galaxy::Spot, ahead: (f64, f64), beta: f64, cx: f64, cy: f64, out: &mut [u8], mask: &dyn Fn(usize, usize) -> bool) {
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
    for y in 0..BH {
        for x in 0..BW {
            let i = (y * BW + x) * 4;
            if !mask(x, y) {
                out[i + 3] = 0;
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
            out[i..i + 3].copy_from_slice(&px);
            out[i + 3] = 255;
        }
    }
}

/// How far the board's stardate has got at u (0..1): fast at first, slowing to the end.
fn ease_board(u: f64) -> f64 {
    1.0 - (1.0 - u.clamp(0.0, 1.0)).powi(3)
}

/// Speed through the trip: up over 1.2 s, held, down over the last 1.2 s; at its most by warp.
fn beta_at(t: f64, dur: f64, warp: f64) -> f64 {
    let most = 1.0 - 0.16 / warp.max(1.0).powf(1.5);
    let up = (t / 1.2).clamp(0.0, 1.0);
    let down = ((dur - t) / 1.2).clamp(0.0, 1.0);
    let e = |x: f64| x * x * (3.0 - 2.0 * x);
    most * e(up.min(down))
}

/// A block's place in the reveal order (0..1), the same every frame.
pub fn reveal_order(x: usize, y: usize, salt: u64) -> f64 {
    dft_sim::noise::unit(dft_sim::noise::hash(salt, x as i64, y as i64, 0x7E1))
}

/// The trip, over everything.
pub fn draw(ctx: &egui::Context, c: &mut Campaign, art: &mut HomeArt, now: f64) {
    let Some(t) = c.trip.clone() else { return };
    let spec = c.spec.clone().unwrap();
    let dur = spec.trip_s;
    let el = (now - t.t0).max(0.0);
    let screen = ctx.content_rect();
    let sky = c.sky.lock().unwrap().clone();
    let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("campaign-trip"));
    let painter = ctx.layer_painter(layer);
    // Swallow the pointer while the trip runs.
    egui::Area::new(egui::Id::new("campaign-trip-area")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        ui.allocate_rect(screen, egui::Sense::click_and_drag());
    });
    // The sky, crowding toward the heading (or black until it is made).
    let (cx, cy) = (0.6, 0.45);
    let beta = beta_at(el, dur, t.trip.warp);
    // In over the world, block by block (0.6 s); out into the city or the body over the last 1.2 s.
    let come_in = (el / 0.6).clamp(0.0, 1.0);
    let go_out = ((el - (dur - 1.2)) / 1.2).clamp(0.0, 1.0);
    // (Out: the last 0.6 s the new body's world comes in under the sky, block by block.)
    let land = if t.home { 0.0 } else { ((el - (dur - 0.6)) / 0.6).clamp(0.0, 1.0) };
    if let Some(sky) = &sky {
        let g = crate::galaxy::Galaxy::new(crate::galaxy::HOME_GALAXY);
        let spot = crate::galaxy::Spot::for_body(&g, c.master.seed);
        let ahead = crate::galaxy::view_start(crate::galaxy::HOME_GALAXY, c.master.seed);
        let ahead = if t.home { ahead } else { ((ahead.0 + crate::galaxy::W as f64 * 0.5) % crate::galaxy::W as f64, ahead.1) };
        art.trip_px.resize(BW * BH * 4, 0);
        let mask = |x: usize, y: usize| reveal_order(x, y, 1) < come_in && (if t.home { reveal_order(x, y, 2) >= go_out } else { reveal_order(x, y, 2) >= land });
        aberrated(sky, &spot, ahead, beta, cx, cy, &mut art.trip_px, &mask);
        let img = egui::ColorImage::from_rgba_unmultiplied([BW, BH], &art.trip_px);
        match &mut art.trip_tex {
            Some(tex) => tex.set(img, egui::TextureOptions::NEAREST),
            None => art.trip_tex = Some(ctx.load_texture("campaign-trip", img, egui::TextureOptions::NEAREST)),
        }
    }
    let px = (screen.width() / BW as f32).max(screen.height() / BH as f32);
    let size = vec2(BW as f32 * px, BH as f32 * px);
    let rect = Rect::from_center_size(screen.center(), size);
    if let Some(tex) = &art.trip_tex {
        painter.image(tex.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    let block = |bx: f32, by: f32| -> Rect { Rect::from_min_size(pos2(rect.min.x + bx * px, rect.min.y + by * px), vec2(px, px)) };
    // Homeward, at the end: the city comes in block by block where the sky goes.
    if t.home && go_out > 0.0 {
        crate::home::city_reveal(ctx, c, art, now, go_out);
    }
    // Out, at the end: the target's body grows ahead, then the world comes in under it.
    // T2/T3: the arc against the knot.
    let arc_cx = cx as f32 * BW as f32;
    let arc_cy = cy as f32 * BH as f32 + BW as f32 / 40.0;
    let arc_r = BW as f32 / 12.0;
    let pulse_u = if t.home { (el / 0.45).clamp(0.0, 1.0) } else { 1.0 };
    let n = 90;
    let shrink = if go_out > 0.0 { 1.0 - go_out as f32 } else { 1.0 };
    for k in 0..n {
        let a = std::f32::consts::PI * (0.12 + 0.76 * k as f32 / (n - 1) as f32);
        for layer in 0..3 {
            let rr = (arc_r + layer as f32 * 1.0) * shrink.max(0.05);
            let (bx, by) = (arc_cx + a.cos() * rr, arc_cy - a.sin() * rr * 0.55);
            let h = reveal_order(k, layer, 9);
            let burnt = h < t.trip.pulse_share * 2.2 && t.home;
            if burnt {
                if pulse_u >= 1.0 {
                    continue;
                }
                // Flash PLASMA (white only on the first frame), falling away.
                let step = if el < 0.02 { 0 } else { 1 + (pulse_u * 4.0) as usize };
                let col = crate::energy_art::PLASMA.0[step.min(crate::energy_art::PLASMA.0.len() - 1)];
                let fall = (pulse_u * pulse_u * 14.0) as f32;
                painter.rect_filled(block(bx.round(), (by + fall).round()), 0.0, c32(col));
                continue;
            }
            if reveal_order(k, layer, 1) >= come_in {
                continue;
            }
            let shade = 14 + (h * 10.0) as u8;
            painter.rect_filled(block(bx.round(), by.round()), 0.0, Color32::from_rgb(shade, shade, shade + 4));
        }
    }
    if land > 0.0 {
        return;
    }
    // T4: the board.
    let u = ease_board(((el - 0.3) / (dur - 1.4)).clamp(0.0, 1.0));
    let tick = (el * 12.0).floor() / 12.0;
    let ub = ease_board(((tick - 0.3) / (dur - 1.4)).clamp(0.0, 1.0));
    let day = t.trip.from_day + (t.trip.to_day - t.trip.from_day) * ub;
    let (y, d, h) = c.master.date_at(day);
    let _ = u;
    let board = format!("{y}  {d:03}  {h:02}");
    let bpx = (px * 1.0).max(2.0).round();
    let fpx = bpx * 2.0;
    let chars: Vec<char> = board.chars().collect();
    let cw = 6.0 * fpx;
    let total_w = chars.len() as f32 * (cw + fpx);
    let top = pos2(screen.center().x - total_w / 2.0, screen.min.y + screen.height() * 0.12);
    let oil = crate::parts::OIL;
    for (i, ch) in chars.iter().enumerate() {
        let x0 = top.x + i as f32 * (cw + fpx);
        if *ch == ' ' {
            continue;
        }
        let flap = Rect::from_min_size(pos2(x0, top.y), vec2(cw, 11.0 * fpx));
        painter.rect_filled(flap, 0.0, c32(oil[0]));
        painter.rect_filled(Rect::from_min_size(pos2(x0, top.y + 5.5 * fpx), vec2(cw, fpx * 0.5)), 0.0, c32(oil[1]));
        crate::blockfont::text(&painter, pos2(x0 + cw / 2.0, top.y + 2.0 * fpx), egui::Align2::CENTER_TOP, &ch.to_string(), fpx, Color32::from_rgb(214, 206, 188), None);
        // A flap falling (3 steps) on the twelfth of a second it changed.
        let since = el - tick;
        if since < 1.0 / 12.0 && el < dur - 1.2 && ub < 0.999 {
            let step = (since * 36.0).floor() as f32;
            painter.rect_filled(Rect::from_min_size(pos2(x0, top.y + step * 3.0 * fpx), vec2(cw, fpx * 2.0)), 0.0, c32(oil[1]));
        }
    }
    let label_px = bpx;
    crate::blockfont::text(&painter, pos2(top.x, top.y - 3.0 * label_px), egui::Align2::LEFT_BOTTOM, "YEAR", label_px, Color32::from_rgb(120, 116, 108), None);
    crate::blockfont::text(&painter, pos2(top.x + 6.0 * (cw + fpx), top.y - 3.0 * label_px), egui::Align2::LEFT_BOTTOM, "DAY", label_px, Color32::from_rgb(120, 116, 108), None);
    crate::blockfont::text(&painter, pos2(top.x + 11.0 * (cw + fpx), top.y - 3.0 * label_px), egui::Align2::LEFT_BOTTOM, "HOUR", label_px, Color32::from_rgb(120, 116, 108), None);
    // The pulse, homeward, said once.
    let dim = Color32::from_rgb(150, 144, 132);
    if t.home && el < dur - 1.2 {
        let s = format!("PULSE  {:.0}% OF THE HAUL  {} BURNT  ALL ENERGY", t.trip.pulse_share * 100.0, mass(t.trip.pulse_kg));
        crate::blockfont::text(&painter, pos2(screen.center().x, top.y + 14.0 * fpx), egui::Align2::CENTER_TOP, &s, bpx, dim, None);
    } else if !t.home && el < dur - 1.2 {
        let s = format!("STARTER SWARM  {}  PULSE {}", mass(t.trip.arrive_kg), mass(t.trip.pulse_kg));
        crate::blockfont::text(&painter, pos2(screen.center().x, top.y + 14.0 * fpx), egui::Align2::CENTER_TOP, &s, bpx, dim, None);
    }
    // T5: the route.
    let ry = screen.max.y - screen.height() * 0.1;
    let (rx0, rx1) = (screen.min.x + screen.width() * 0.2, screen.max.x - screen.width() * 0.2);
    let dots = 48;
    for k in 0..=dots {
        if k % 2 == 1 {
            continue;
        }
        let x = rx0 + (rx1 - rx0) * k as f32 / dots as f32;
        painter.rect_filled(Rect::from_center_size(pos2(x.round(), ry.round()), vec2(bpx, bpx)), 0.0, Color32::from_rgb(70, 68, 66));
    }
    let bead = rx0 + (rx1 - rx0) * ub as f32;
    painter.rect_filled(Rect::from_center_size(pos2(bead.round(), ry.round()), vec2(bpx * 3.0, bpx * 3.0)), 0.0, Color32::from_rgb(196, 170, 100));
    crate::blockfont::text(&painter, pos2(rx0 - 3.0 * bpx, ry), egui::Align2::RIGHT_CENTER, &t.from, bpx, dim, None);
    crate::blockfont::text(&painter, pos2(rx1 + 3.0 * bpx, ry), egui::Align2::LEFT_CENTER, &t.to, bpx, dim, None);
    let left = t.trip.ly * (1.0 - ub);
    crate::blockfont::text(&painter, pos2((rx0 + rx1) / 2.0, ry + 4.0 * bpx), egui::Align2::CENTER_TOP, &format!("{left:.3} LY   WARP {:.2}", t.trip.warp), bpx, dim, None);
    // Outward, at the end: the body ahead, growing, then gone into the world.
    if !t.home {
        crate::home::target_arrival(&painter, c, art, rect, px, el, dur);
    }
    let _ = Pos2::ZERO;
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

pub fn _unused(_: &TripShow) {}
