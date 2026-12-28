//! The shepherd, "the halter" (docs/art-direction/2026-12-28-unit-set/
//! direction.md, lottery units): a 16 x 10 yoke of bare STEEL plates over an
//! OIL frame, three curved laser arms hanging from it, their emitters lit
//! ION. It hovers over its spot; the arms' beams draw a stepped circular
//! kerf (one block, ION, cooling behind them to the glass the world keeps)
//! round a ball of ground; the ball lifts out whole, its strata intact, on a
//! contiguous tow beam, and the shepherd climbs past the mother swarm and
//! away with it.
//!
//! The sim (dft-sim units/rig_shepherd.rs): states 1 taking station,
//! 2 cutting, 3 lifting, 4 towing; `mark` the ball's middle, `a` its radius,
//! `b` the cut's progress; `pts` the ball's cells, packed (x = material * 256
//! + dx + 128, y = colour * 256 + dy + 128).

use super::*;
use crate::look::ION;
use crate::parts::{OIL, STEEL};

/// The yoke over the ball's top while cutting (m): as the sim's.
const STATION_M: f32 = 8.0;

/// The yoke, top row first, 16 wide (u -8..7): `#` STEEL plate, `o` OIL
/// frame, `L` its lamp, `r` a rib.
const YOKE: [&str; 9] = [
    "    ########    ",
    "  ###r####r###  ",
    " #####rLLr##### ",
    "######oooo######",
    "#####oo  oo#####",
    "####oo    oo####",
    "###oo      oo###",
    " #oo        oo# ",
    "  o          o  ",
];

/// A world point in the rig's frame (u along, w up; m).
fn to_frame(f: &Frame, x: f64, y: f64) -> (f32, f32) {
    let (s, c) = (f.angle as f64).sin_cos();
    let (dx, dy) = (x - f.x, y - f.y);
    ((dx * c + dy * s) as f32, (-dx * s + dy * c) as f32)
}

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let rad = rg.a.max(2.0);
    let cutting = rg.state == 2;
    let towing = rg.state >= 3 && rg.state != dft_sim::swarm::RIG_LEAVE;
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
    for (row, line) in YOKE.iter().enumerate() {
        let w = 9 - row as i32;
        // (Plates in courses: a darker seam every third row.)
        for (c, ch) in line.bytes().enumerate() {
            let u = c as i32 - 8;
            let colour = match ch {
                b'#' => if row % 3 == 2 && sh(id, u, 7) < 0.7 { grain(STEEL[2], id, u, w) } else { grain(STEEL[if row == 0 { 0 } else { (sh(id, u, w) * 1.9) as usize }], id, u, w) },
                b'o' => grain(OIL[(sh(id, u, w) * 1.9) as usize], id, u, w),
                b'r' => grain(STEEL[2], id, u, w),
                b'L' => f.light(1.0),
                _ => continue,
            };
            pen.block(u as f32, w as f32, colour);
        }
    }
    // The arms: three curved, jointed arms from the yoke down to emitters
    // round the ball's top at the ground (folded up while towing).
    let ground_w = -STATION_M + 4.0;
    let tips: [(f32, f32); 3] = if towing {
        [(-9.0, 1.0), (0.0, -2.0), (9.0, 1.0)]
    } else {
        [(-(rad + 3.0), ground_w + 1.0), (0.0, ground_w - 1.0), (rad + 3.0, ground_w + 1.0)]
    };
    for (k, (root, tip)) in [((-6.0f32, 1.0f32), tips[0]), ((0.0, 5.0), tips[1]), ((5.0, 1.0), tips[2])].into_iter().enumerate() {
        // (Bowed outward at the middle: a curve, never a straight bar.)
        let bow = if k == 1 { 0.0 } else { (tip.0 - root.0).signum() * 3.0 };
        let n = 10;
        let mut last = (root.0.round() as i32, root.1.round() as i32);
        for i in 1..=n {
            let s = i as f32 / n as f32;
            let u = root.0 + (tip.0 - root.0) * s + bow * 4.0 * s * (1.0 - s);
            let w = root.1 + (tip.1 - root.1) * s + 2.0 * s * (1.0 - s);
            let q = (u.round() as i32, w.round() as i32);
            // (Two blocks thick near the root, one at the emitter.)
            if s < 0.6 {
                pen.line((last.0 + 1, last.1), (q.0 + 1, q.1), |_, uu, ww| grain(OIL[0], id, uu, ww));
            }
            pen.line(last, q, |j, uu, ww| if (i + j) % 4 == 0 { grain(OIL[0], id, uu, ww) } else { grain(STEEL[1 + (sh(id, uu, ww) * 1.8) as usize], id, uu, ww) });
            last = q;
        }
        // The emitter.
        let lit = if cutting { c3(ION.at(0.1), 1.0) } else { c3(ION.at(0.6), 0.8) };
        pen.block(tip.0.round(), tip.1.round() - 1.0, lit);
    }
    // The beams: from the emitters to the three points the kerf is at.
    let rr = rg.mark.0.hypot(rg.mark.1).max(1.0);
    let (ux, uy) = (rg.mark.0 / rr, rg.mark.1 / rr);
    // (The sim moved the cut on at the start of this second; the beams sweep
    // that share over it.)
    let step = 1.0 / crate::tune::screen("shepherd_cut_s", 8.0).max(1.0) as f32;
    let sec = ((f.now - rg.t0) / (rg.t1 - rg.t0).max(0.1)).clamp(0.0, 1.0) as f32;
    let b_now = (rg.b - step * (1.0 - sec)).max(0.0);
    if cutting {
        let flick = sh(id, (f.real_t * 24.0) as i32, 5);
        let mut pts: Vec<(f64, f64, f32, f32)> = Vec::new();
        for k in 0..3 {
            let phi = (k as f64 + b_now as f64) * std::f64::consts::TAU / 3.0;
            let rc = rad as f64 + 0.5;
            // (Round from straight down, toward the body's side, as the sim's.)
            let (sd, cd) = phi.sin_cos();
            let px = rg.mark.0 + rc * (sd * -uy + cd * -ux);
            let py = rg.mark.1 + rc * (sd * ux + cd * -uy);
            let (pu, pw) = to_frame(f, px, py);
            pts.push((px, py, pu, pw));
        }
        // (Left emitter to the leftmost point, and so on.)
        pts.sort_by(|a, b| a.2.total_cmp(&b.2));
        for (k, &(px, py, pu, pw)) in pts.iter().enumerate() {
            let tip = tips[k];
            let core = c3(ION.at(0.15 + 0.1 * flick as f64), 1.0);
            let edge = c3(ION.at(0.4), 0.9);
            pen.line((tip.0.round() as i32, tip.1.round() as i32 - 1), (pu.round() as i32, pw.round() as i32), |j, _, _| if j % 3 == 1 { edge } else { core });
            crate::fx::emit(px, py, 7.0, [160.0, 215.0, 255.0], 0.7 + 0.3 * flick);
            if flick < 0.3 {
                crate::fx::spark(px, py, 1, [200.0, 230.0, 255.0], 7.0);
            }
        }
    }
    // The tow beam: a column of blocks from the yoke to the ball's top.
    if towing {
        let n = (STATION_M as i32) + 1;
        for i in 1..n {
            let pulse = ((i as f32 * 0.4 - f.real_t as f32 * 3.0).rem_euclid(1.0)) < 0.25;
            let c = if pulse { c3(ION.at(0.05), 1.0) } else { c3(ION.at(0.35), 0.9) };
            pen.block(0.0, -(i as f32), c);
            if i % 2 == 0 {
                pen.block(-1.0, -(i as f32), c3(ION.at(0.55), 0.7));
            }
        }
        let (bx, by) = f.world(0.0, -STATION_M * 0.5);
        crate::fx::emit(bx, by, 10.0, [160.0, 215.0, 255.0], 0.6);
    }
    drop(pen);

    // The kerf behind the beams: its last cells still white-hot ION,
    // cooling to the glass the world shows.
    if cutting {
        let c0 = (rg.mark.0.floor() as i64, rg.mark.1.floor() as i64);
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(c0.0 as f64, c0.1 as f64), f.half, 0.0);
        let k = rad.ceil() as i64 + 2;
        for dy in -k..=k {
            for dx in -k..=k {
                let (px, py) = ((c0.0 + dx) as f64 + 0.5 - rg.mark.0, (c0.1 + dy) as f64 + 0.5 - rg.mark.1);
                let d = (px * px + py * py).sqrt();
                if d <= rad as f64 || d > rad as f64 + 1.0 {
                    continue;
                }
                let down = -(px * ux + py * uy);
                let side = px * -uy + py * ux;
                let phi = side.atan2(down).rem_euclid(std::f64::consts::TAU);
                let kk = (phi / (std::f64::consts::TAU / 3.0)).fract() as f32;
                let age = b_now - kk;
                if !(0.0..0.35).contains(&age) {
                    continue;
                }
                pen.block(dx as f32, dy as f32, c3(ION.at((age / 0.35) as f64 * 0.85), 1.0));
            }
        }
    }
    // The ball, whole, its own cells and colours, hanging on the beam.
    if towing && !rg.pts.is_empty() {
        let c0 = (rg.mark.0.floor() as i64, rg.mark.1.floor() as i64);
        let (s, c) = (f.angle as f64).sin_cos();
        let drop_m = (STATION_M + rad + 0.5) as f64;
        let ball = (f.x + drop_m * s, f.y - drop_m * c);
        let (ox, oy) = (ball.0 - rg.mark.0, ball.1 - rg.mark.1);
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(c0.0 as f64 + ox, c0.1 as f64 + oy), f.half, 0.0);
        for &(x, y) in &rg.pts {
            let dx = (x.rem_euclid(256.0) - 128.0) as f32;
            let dy = (y.rem_euclid(256.0) - 128.0) as f32;
            let rgb = (y / 256.0).floor() as u32;
            let k = [((rgb >> 16) & 255) as f32 / 255.0, ((rgb >> 8) & 255) as f32 / 255.0, (rgb & 255) as f32 / 255.0];
            pen.block(dx, dy, c3(k, 1.0));
        }
    }
}
