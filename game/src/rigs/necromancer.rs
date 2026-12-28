//! The necromancer, "the burying beetle" (docs/art-direction/2026-12-28-unit-
//! set/direction.md, lottery units): an 18 x 5 OIL-black ship with two
//! PRIMER-orange bands across its wing cases, a spine strip of lit cells
//! along its back that goes dark as the swarm's reserve it draws on runs
//! down, STEEL mandible clamps under its head. It flies fast and nose-first,
//! dives onto a wreck, clamps on, and welds for 1-2 s (a white-yellow arc at
//! the clamps, FIRE sparks falling); the wreck rises and flies stiffly to its
//! flock, sparking for its first 2 s.
//!
//! The sim (dft-sim units/rig_necromancer.rs): state 1 looking, 2 diving,
//! 3 welding, 4 out of energy; `d` the reserve's fill; `pts` the wrecks in
//! flight, four points each (from, to, (t0, t1), (flock, 0)).

use super::*;
use crate::parts::{OIL, OIL_SHEEN, PRIMER, STEEL};

/// The hull, top row first, 18 wide (u -9..8, front at +u): `#` OIL
/// carapace, `B` the orange bands, `s` the spine's lit cells, `r` a rib
/// (sheen), `h` the head, `E` its lamp, `l` legs, `c` the mandible clamps.
const HULL: [&str; 5] = [
    "    ssssssssss    ",
    "  ##BB#r##BB#r##  ",
    " #BBBB#r#BBBB#rhh ",
    "##BBB##r##BBB#rhhE",
    "  l  l   l   l  cc",
];

/// Spine cells (the `s` count above).
const SPINE: usize = 10;

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let welding = rg.state == 3;
    let flying = !welding;
    // Which way it flies (the sim's step this second): it faces its motion,
    // nose dipped on a dive, level when hovering.
    let (dx, dy) = (rg.to.0 - rg.from.0, rg.to.1 - rg.from.1);
    let (sa, ca) = (f.angle as f64).sin_cos();
    let along = dx * ca + dy * sa;
    let rise = -dx * sa + dy * ca;
    let face = if along.abs() > 2.0 { along.signum() as f32 } else { f.face };
    let speed = (dx * dx + dy * dy).sqrt();
    let pitch = if flying && speed > 3.0 { ((rise / speed.max(1.0)) as f32).clamp(-0.8, 0.8) * 0.9 } else { 0.0 };
    // (Hovering: a slow bob, a block either way.)
    let bob = if rg.state == 1 || rg.state == 4 { ((f.now * 1.3 + id as f64).sin() * 1.0).round() as f32 } else { 0.0 };
    let angle = f.angle + pitch * face;
    let p = v.to_screen(f.x, f.y);
    let mut pen = Pen::new(&mut *pos, &mut *col, p, f.half, angle);
    let lit = (rg.d.clamp(0.0, 1.0) * SPINE as f32).ceil() as usize;
    let out = rg.state == 4;
    let mut spine_i = 0usize;
    for (row, line) in HULL.iter().enumerate() {
        let w = 4 - row as i32;
        for (c, ch) in line.bytes().enumerate() {
            if ch == b' ' {
                continue;
            }
            let u = c as i32 - 9;
            // Legs tuck up in flight; clamps open and shut on a weld.
            let (uu, ww) = match ch {
                b'l' if flying => (u - 1, w + 1),
                b'c' if welding => (u, w - 1 - ((f.now * 6.0).fract() < 0.5) as i32),
                _ => (u, w),
            };
            let colour = match ch {
                b'#' => {
                    // Wing cases: OIL, a sheen on the top row of each.
                    if row == 1 && sh(id, u, w) < 0.5 { c3(OIL_SHEEN, 0.55) } else { grain(OIL[(sh(id, u, w) * 1.9) as usize], id, u, w) }
                }
                b'B' => grain(PRIMER[if row == 3 { 2 } else { (sh(id, u, w) * 1.8) as usize }], id, u, w),
                b'r' => c3(OIL_SHEEN, 0.75),
                b'h' => grain(OIL[0], id, u, w),
                b'E' => f.light(1.0),
                b'l' => lin(0.1, 0.09, 0.1),
                b'c' => grain(STEEL[1], id, u, w),
                b's' => {
                    let k = spine_i;
                    spine_i += 1;
                    // Lit from the head back; a dark cell for each tenth of
                    // the reserve gone (none at all out of energy).
                    if !out && SPINE - 1 - k < lit { f.light(0.9 + 0.1 * sh(id, k as i32, 9)) } else { c3(OIL[1], 1.6) }
                }
                _ => continue,
            };
            pen.block(uu as f32 * face, ww as f32 + bob, colour);
        }
    }
    drop(pen);
    // The weld: an arc at the clamps, sparks falling, its light.
    if welding {
        let (wx, wy) = {
            let (s, c) = (angle as f64).sin_cos();
            let (u, w) = (8.0 * face as f64, -1.0);
            (f.x + u * c - w * s, f.y + u * s + w * c)
        };
        let flick = sh(id, (f.real_t * 30.0) as i32, 3);
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(wx, wy), f.half, angle);
        let arc = if flick < 0.5 { lin(1.0, 0.97, 0.8) } else { lin(1.0, 0.85, 0.45) };
        pen.block(0.0, 0.0, arc);
        if flick > 0.3 {
            pen.block(face, -1.0, lin(1.0, 0.75, 0.3));
        }
        drop(pen);
        crate::fx::emit(wx, wy, 9.0, [255.0, 235.0, 180.0], 0.6 + 0.4 * flick);
        if flick < 0.35 {
            crate::fx::spark(wx, wy, 2, [255.0, 190.0, 90.0], 9.0);
        }
    }
    // The raised wrecks, flying stiffly home to their flocks.
    for w in rg.pts.chunks_exact(4) {
        let (from, to, (t0, t1)) = (w[0], w[1], w[2]);
        if f.now < t0 || f.now > t1 {
            continue;
        }
        let k = ((f.now - t0) / (t1 - t0).max(0.1)).clamp(0.0, 1.0);
        // Up off the ground first, then over to the flock: an arc.
        let e = k * k * (3.0 - 2.0 * k);
        let d = (to.0 - from.0).hypot(to.1 - from.1);
        let lift = (6.0 + d * 0.25) * (std::f64::consts::PI * k).sin();
        let px = from.0 + (to.0 - from.0) * e;
        let py = from.1 + (to.1 - from.1) * e;
        let rr = px.hypot(py).max(1.0);
        let (x, y) = (px + px / rr * lift, py + py / rr * lift);
        // Stiff: held at one tilt, jerking a step now and then (never smooth).
        let seed = (from.0 * 7.0 + from.1 * 13.0) as i32;
        let jerk = ((f.now - t0) * 2.0).floor() as i32;
        let tilt = (sh(id, seed, jerk) - 0.5) * 0.6;
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(x, y), f.half, f.angle + tilt);
        let scrap = [150.0 / 255.0, 160.0 / 255.0, 175.0 / 255.0];
        let hot = f.now - t0 < 2.0;
        for (u, ww, c) in [(-1, 0, grain(scrap, id, seed, 0)), (0, 0, grain(scrap, id, seed, 1)), (1, 0, c3(OIL[0], 1.4)), (0, 1, grain(scrap, id, seed, 2)), (-1, 1, c3(OIL[0], 1.3))] {
            pen.block(u as f32, ww as f32, c);
        }
        // Its lamp lit again; the fresh weld seam glowing while it cools.
        pen.block(1.0, 1.0, f.light(0.9));
        if hot {
            let glow = (1.0 - (f.now - t0) / 2.0) as f32;
            pen.block(0.0, -1.0, lin(1.0 * glow + 0.3, 0.6 * glow + 0.2, 0.25 * glow + 0.1));
        }
        drop(pen);
        if hot {
            let q = sh(id, seed, (f.real_t * 20.0) as i32);
            crate::fx::emit(x, y, 5.0, [255.0, 200.0, 120.0], 0.5 * (1.0 - (f.now - t0) / 2.0) as f32);
            if q < 0.25 {
                crate::fx::spark(x, y, 1, [255.0, 180.0, 80.0], 6.0);
            }
        }
    }
}
