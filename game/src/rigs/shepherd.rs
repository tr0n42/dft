//! The shepherd, "the halter" (docs/art-direction/2026-12-28-unit-set/
//! direction.md, lottery units): a 16 x 10 yoke of bare STEEL plates over an
//! OIL frame, three curved laser arms hanging from it, their emitters lit
//! ION. It hovers over its spot; the arms' beams (each one contiguous body two
//! blocks wide, steady edges, a pulse brightening the whole beam: the art
//! critic, 28 Dec, they were dashed) cut a kerf down round the ball's lower
//! half and up its sides. The cut shows on the ground's own cells (the art
//! director's answer 3): at each beam's contact a 2 x 2 of ION[1] with one
//! ION[0] pixel; behind it 3-5 cells cooling through FIRE to the glass the
//! world keeps. No lit ring.
//!
//! Then the break-free (the director's answer 4 to the cinematic critic):
//! (1) the strain, a second: the ball cut free and on the beam, shuddering a
//! block side to side, the beam stepping brighter twice, dark cracks running
//! out from the kerf into the ground; (2) the snap: the ball jumps 2 blocks,
//! dust pours along the hole's rim over a second, the wedges over its
//! shoulders peel off and fall back in (the sim's), glass glints among them;
//! (3) the climb, the ball tumbling slowly (its strata turning) on a steady
//! tow beam. The hole stays, glass-lined, its lip slumping in (the sim's).
//!
//! The sim (dft-sim units/rig_shepherd.rs): states 1 taking station,
//! 2 cutting, 3 straining, 4 towing; `mark` the ball's middle, `a` its radius,
//! `b` the cut's progress; `pts` the ball's cells, packed (x = material * 256
//! + dx + 128, y = colour * 256 + dy + 128).

use super::*;
use crate::look::ION;
use crate::parts::{OIL, OIL_SHEEN, STEEL};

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

/// The point at `s` (0-1) along the kerf's U round the ball (radius `rad` at `mark`, the
/// body's up `u`): down the near wall from the surface, round the lower half, up the far wall;
/// as the sim's `shepherd_ring` orders its cells. World coords.
fn along_u(mark: (f64, f64), up: (f64, f64), rad: f64, s: f64) -> (f64, f64) {
    let side_v = (-up.1, up.0);
    let rc = rad + 0.5;
    let total = (2.0 + std::f64::consts::PI) * rad;
    let at = s.clamp(0.0, 1.0) * total;
    let (side, down) = if at < rad {
        (-rc, -(rad - at))
    } else if at < total - rad {
        let a = (at - rad) / rad;
        (-rc * a.cos(), rc * a.sin())
    } else {
        (rc, -(at - (total - rad)))
    };
    (mark.0 + side_v.0 * side - up.0 * down, mark.1 + side_v.1 * side - up.1 * down)
}

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let rad = rg.a.max(2.0);
    let cutting = rg.state == 2;
    let straining = rg.state == 3;
    let towing = rg.state == 4;
    let since = (f.now - rg.since) as f32;
    let rr = rg.mark.0.hypot(rg.mark.1).max(1.0);
    let up = (rg.mark.0 / rr, rg.mark.1 / rr);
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
    // round the ball's top at the ground (folded up once it has the ball).
    let ground_w = -STATION_M + 4.0;
    let folded = straining || towing || rg.state == dft_sim::swarm::RIG_LEAVE;
    let tips: [(f32, f32); 3] = if folded {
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
        let lit = if cutting { c3(ION.0[1], 1.0) } else { c3(ION.0[3], 0.9) };
        pen.block(tip.0.round(), tip.1.round() - 1.0, lit);
    }
    // The beams: from the emitters to the three points the kerf is at, each one body two blocks
    // wide, its brightness pulsing as a whole.
    // (The sim moved the cut on at the start of this second; the beams sweep that share over it.)
    let step = 1.0 / crate::tune::screen("shepherd_cut_s", 8.0).max(1.0) as f32;
    let sec = ((f.now - rg.t0) / (rg.t1 - rg.t0).max(0.1)).clamp(0.0, 1.0) as f32;
    let b_now = (rg.b - step * (1.0 - sec)).max(0.0);
    let mut contacts: Vec<(f64, f64)> = Vec::new();
    if cutting {
        let pulse = ((f.real_t * 2.3).sin() * 0.5 + 0.5) as f32;
        let core = c3(if pulse > 0.6 { ION.0[1] } else { ION.0[2] }, 1.0);
        let mut pts: Vec<(f64, f64, f32, f32)> = Vec::new();
        for k in 0..3 {
            let s = ((k as f64 + b_now as f64) / 3.0).min(1.0);
            let (px, py) = along_u(rg.mark, up, rad as f64, s);
            let (pu, pw) = to_frame(f, px, py);
            pts.push((px, py, pu, pw));
        }
        // (Left emitter to the leftmost point, and so on.)
        pts.sort_by(|a, b| a.2.total_cmp(&b.2));
        for (k, &(px, py, pu, pw)) in pts.iter().enumerate() {
            let tip = tips[k];
            let a = (tip.0.round() as i32, tip.1.round() as i32 - 1);
            let b = (pu.round() as i32, pw.round() as i32);
            // (The second block of its width on the side away from the yoke's middle.)
            let off = if a.0 >= 0 { 1 } else { -1 };
            pen.line(a, b, |_, _, _| core);
            pen.line((a.0 + off, a.1), (b.0 + off, b.1), |_, _, _| core);
            crate::fx::emit(px, py, 7.0, [160.0, 215.0, 255.0], 0.6 + 0.3 * pulse);
            if sh(id, (f.real_t * 24.0) as i32, k as i32) < 0.25 {
                crate::fx::spark(px, py, 1, [255.0, 200.0, 120.0], 7.0);
            }
            contacts.push((px, py));
        }
    }
    // The tow beam: from the yoke to the ball's top, two blocks wide, contiguous; during the
    // strain it steps brighter twice, then holds with a pulse through the whole of it.
    if straining || towing {
        let drop_m = if towing { STATION_M } else { (rg.from.0 - rg.mark.0).hypot(rg.from.1 - rg.mark.1) as f32 - rad - 0.5 };
        let n = drop_m.round().max(2.0) as i32;
        let c = if straining {
            c3(ION.0[if since < 0.3 { 3 } else if since < 0.6 { 2 } else { 1 }], 1.0)
        } else {
            let pulse = ((f.real_t * 2.0).sin() * 0.5 + 0.5) as f32;
            c3(if pulse > 0.7 { ION.0[1] } else { ION.0[2] }, 1.0)
        };
        for i in 1..n {
            pen.block(0.0, -(i as f32), c);
            pen.block(-1.0, -(i as f32), c);
        }
        let (bx, by) = f.world(0.0, -drop_m * 0.5);
        crate::fx::emit(bx, by, 10.0, [160.0, 215.0, 255.0], if straining { 0.4 + 0.3 * since.min(1.0) } else { 0.6 });
    }
    drop(pen);

    let c0 = (rg.mark.0.floor() as i64, rg.mark.1.floor() as i64);
    // The kerf at work: each beam's contact a 2 x 2 of ION[1] with one ION[0] pixel; behind it,
    // the cells it cut in the last second cooling through FIRE (molten rock) to the world's glass.
    if cutting {
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(c0.0 as f64, c0.1 as f64), f.half, 0.0);
        let total = (2.0 + std::f64::consts::PI) * rad as f64;
        let k = rad.ceil() as i64 + 5;
        for dy in -k..=k {
            for dx in -k..=k {
                let (px, py) = ((c0.0 + dx) as f64 + 0.5 - rg.mark.0, (c0.1 + dy) as f64 + 0.5 - rg.mark.1);
                let d = (px * px + py * py).sqrt();
                let down = -(px * up.0 + py * up.1);
                let side = px * -up.1 + py * up.0;
                let r0 = rad as f64;
                let at = if down >= 0.0 {
                    if d <= r0 || d > r0 + 1.0 {
                        continue;
                    }
                    r0 + down.atan2(-side) * r0
                } else {
                    let h = -down;
                    if side.abs() <= r0 || side.abs() > r0 + 1.0 || h > r0 + 0.5 {
                        continue;
                    }
                    if side < 0.0 { r0 - h.min(r0) } else { total - r0 + h.min(r0) }
                };
                let kk = ((at / total * 3.0).fract()) as f32;
                // (Two seconds of the sweep behind each contact: 3-5 cells cooling.)
                let age = (b_now - kk) / (2.0 * step).max(1e-3);
                if !(0.0..1.0).contains(&age) {
                    continue;
                }
                let fire = crate::eships::FIRE[if age < 0.3 { 1 } else if age < 0.6 { 2 } else { 3 }];
                pen.block(dx as f32, dy as f32, c3(fire, 1.0));
            }
        }
        for &(px, py) in &contacts {
            let (cx, cy) = ((px.floor() as i64 - c0.0) as f32, (py.floor() as i64 - c0.1) as f32);
            for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                pen.block(cx + du - 0.5, cy + dw - 0.5, c3(ION.0[1], 1.0));
            }
            pen.block(cx, cy, c3(ION.0[0], 1.0));
        }
    }
    // The strain: dark cracks running out from the kerf into the ground, growing.
    if straining {
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(c0.0 as f64, c0.1 as f64), f.half, 0.0);
        let grow = (since / 0.8).clamp(0.0, 1.0);
        for i in 0..6 {
            let s = (i as f64 + 0.3 + 0.4 * sh(id, i, 81) as f64) / 6.0;
            let (px, py) = along_u(rg.mark, up, rad as f64 + 0.5, s);
            let (ox, oy) = (px - rg.mark.0, py - rg.mark.1);
            let ol = ox.hypot(oy).max(1e-3);
            let n = (1.0 + (1.0 + 3.0 * sh(id, i, 82)) * grow).round() as i32;
            for j in 0..n {
                let jog = ((sh(id, i * 7 + j, 83) - 0.5) * 1.6) as f64;
                let q = (ox + ox / ol * j as f64 - oy / ol * jog, oy + oy / ol * j as f64 + ox / ol * jog);
                pen.block((q.0 + rg.mark.0 - c0.0 as f64).floor() as f32, (q.1 + rg.mark.1 - c0.1 as f64).floor() as f32, c3(OIL[1], 0.7));
            }
        }
    }
    // The ball, whole, its own cells and colours (with the ground's speckle): shuddering in
    // its place on the strain, then jumped free and tumbling slowly on the beam as it climbs.
    if (straining || towing) && !rg.pts.is_empty() {
        let (centre, turn) = if straining {
            let k = (f.now * 3.1 * std::f64::consts::TAU).sin();
            let jig = if since > 0.15 { k.signum() * if k.abs() > 0.3 { 1.0 } else { 0.0 } } else { 0.0 };
            let side = (-up.1, up.0);
            ((rg.mark.0 + side.0 * jig, rg.mark.1 + side.1 * jig), 0.0f32)
        } else {
            let (s, c) = (f.angle as f64).sin_cos();
            // (The snap's jump: 2 blocks over where the beam would hang it.)
            let drop_m = (STATION_M + rad + 0.5 - 2.0) as f64;
            let spin = (5.0 + 10.0 * sh(id, 3, 85)) * if sh(id, 4, 85) < 0.5 { -1.0 } else { 1.0 };
            ((f.x + drop_m * s, f.y - drop_m * c), (spin * since).to_radians())
        };
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(centre.0, centre.1), f.half, turn);
        let (fx0, fy0) = (rg.mark.0 - c0.0 as f64 - 0.5, rg.mark.1 - c0.1 as f64 - 0.5);
        for &(x, y) in &rg.pts {
            let dx = (x.rem_euclid(256.0) - 128.0) as f32;
            let dy = (y.rem_euclid(256.0) - 128.0) as f32;
            let rgb = (y / 256.0).floor() as u32;
            let k = [((rgb >> 16) & 255) as f32 / 255.0, ((rgb >> 8) & 255) as f32 / 255.0, (rgb & 255) as f32 / 255.0];
            let speck = 0.86 + 0.24 * sh(id ^ 0x5BE, dx as i32, dy as i32);
            pen.block(dx - fx0 as f32, dy - fy0 as f32, c3(k, speck));
        }
    }
    // The snap, seen at the hole: dust pouring along its rim for a second, and glass glints
    // falling in among the wedges.
    let brk = crate::tune::spectacle(dft_sim::spectacle::Part::ShepherdBreak) as f32;
    if towing && since < 1.2 {
        let side = (-up.1, up.0);
        let g = (rg.mark.0 + up.0 * (rad as f64 + 0.5), rg.mark.1 + up.1 * (rad as f64 + 0.5));
        for s in [-1.0f64, 1.0] {
            let k = (sh(id, (since * 4.0) as i32, s as i32 + 5) * 3.0) as f64;
            let p = (g.0 + side.0 * s * (rad as f64 + 1.0 + k), g.1 + side.1 * s * (rad as f64 + 1.0 + k));
            crate::smoke::wisp(p.0, p.1, f.now, 2.5 * brk * (1.0 - since / 1.2), s, 0.0);
        }
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(g.0, g.1), f.half, f.angle);
        let fall = 0.5 * 9.8 * (since as f64).powi(2);
        for i in 0..((6.0 * brk.sqrt()).round() as i32).clamp(2, 12) {
            let s = if i % 2 == 0 { -1.0 } else { 1.0 };
            let u = s * (rad as f64 * (0.3 + 0.6 * sh(id, i, 86) as f64)) - s * 1.5 * since as f64;
            let w = -fall * (0.6 + 0.6 * sh(id, i, 87) as f64) - 1.0;
            if w < -(2.0 * rad as f64) {
                continue;
            }
            let glint = if ((f.real_t * 6.0) as i32 + i).rem_euclid(3) == 0 { c3(STEEL[0], 1.0) } else { c3(OIL_SHEEN, 0.9) };
            pen.block(u.round() as f32, w.round() as f32, glint);
        }
    }
}
