//! The Eater of Worlds on screen (docs/art-direction/2026-12-28-unit-set/
//! direction.md): a worm of segments 24 blocks across and 30 long, joined by
//! thrust rams that push it on as a tunnel-boring machine pushes off its
//! segment ring (a wave of ram extensions running down its body), seen in the
//! rock of the cross-section along the path it bored. Its mouth is a
//! cutterhead of lamprey tooth plates round a lopsided lensing hole that
//! shows the exit's sky (no portal swirl). The exit hangs over the flock,
//! held by four claws from one side (never a ring), a waterfall of rubble
//! pouring out of it (the sim's thrown clumps fall with it).

use super::*;
use crate::parts::{BRASS, OIL, STEEL};

/// Bone, for the ring plates and the claws.
const BONE: [f32; 3] = [0.74, 0.70, 0.60];

fn put(pen: &mut Pen, f: &Frame, u: i32, w: i32, c: [f32; 4]) {
    pen.block(u as f32 * f.face, w as f32, c);
}

/// Broken rock: near-grey browns and greys.
fn rubble(id: u32, n: i32) -> [f32; 4] {
    let d = 0.3 + 0.3 * sh(id ^ 0x2C, n, 5);
    lin(d * 1.05, d * 0.98, d * 0.9)
}

/// The exit's sky, seen through the hole: near-black with the swarm's lamp
/// colour in it and a few stars.
fn sky(f: &Frame, id: u32, u: i32, w: i32, edge: f32) -> [f32; 4] {
    if edge > 0.0 {
        return f.light(0.6 + 0.5 * edge);
    }
    if sh(id ^ 0x57A, u, w) < 0.05 {
        return lin(0.8, 0.82, 0.9);
    }
    lin(0.02, 0.025, 0.05)
}

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let t = f.now as f32;
    let (sa, ca) = (f.angle as f64).sin_cos();
    let to_body = |p: (f64, f64)| -> (f32, f32) {
        let (dx, dy) = (p.0 - f.x, p.1 - f.y);
        (((dx * ca + dy * sa) as f32) * f.face, (-dx * sa + dy * ca) as f32)
    };
    let descending = rg.state == dft_sim::swarm::RIG_DESCEND;
    let leaving = rg.state == dft_sim::swarm::RIG_LEAVE;
    // Its path from the mouth back (in its frame): the places the sim gave,
    // newest first, then straight up out of the ground it went in by (the
    // body still coming down into its hole), or straight up (coming down) /
    // down (going up) in the air.
    let mut path: Vec<(f32, f32)> = vec![(0.0, 0.0)];
    if descending {
        path.push((0.0, 400.0));
    } else if leaving {
        path.push((0.0, -400.0));
    } else {
        // (The newest place is where the mouth is going this second, ahead
        // of where it is drawn: left out.)
        for &p in rg.pts.iter().rev().skip(1) {
            let q = to_body(p);
            if (q.0 - path.last().unwrap().0).hypot(q.1 - path.last().unwrap().1) > 0.3 {
                path.push(q);
            }
        }
        let first = rg.pts.first().copied().unwrap_or(rg.goal);
        if (first.0 - rg.goal.0).hypot(first.1 - rg.goal.1) < 1.0 {
            let g = to_body(rg.goal);
            path.push((g.0, g.1 + 400.0));
        }
    }
    // Arc length along it.
    let mut acc = vec![0.0f32];
    for i in 1..path.len() {
        let d = (path[i].0 - path[i - 1].0).hypot(path[i].1 - path[i - 1].1);
        acc.push(acc[i - 1] + d);
    }
    let at = |d: f32| -> ((f32, f32), (f32, f32)) {
        let d = d.max(0.0);
        let mut i = 1;
        while i < path.len() - 1 && acc[i] < d {
            i += 1;
        }
        let (a, b) = (path[i - 1], path[i]);
        let seg = (acc[i] - acc[i - 1]).max(1e-3);
        let k = (d - acc[i - 1]) / seg;
        let tan = ((a.0 - b.0) / seg, (a.1 - b.1) / seg);
        ((a.0 + (b.0 - a.0) * k, a.1 + (b.1 - a.1) * k), tan)
    };
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);

    // ---- The body: six segments, the rams between them extending in a
    // wave from the mouth back (each push moves it on). ----
    let mut d0 = 7.0f32;
    for i in 0..5 {
        let ph = (t * 0.45 - i as f32 * 0.17).rem_euclid(1.0);
        let gap = 1.0 + 3.0 * (ph * std::f32::consts::PI).sin().max(0.0);
        // The rams in the gap: three rods of STEEL over dark sinew.
        let mut d = d0;
        while d < d0 + gap {
            let (p, tn) = at(d);
            let n = (-tn.1, tn.0);
            for v in -9..=9 {
                let rod = v == -8 || v == 0 || v == 8;
                let c = if rod { grain(STEEL[0], id, i, v) } else { lin(0.3, 0.09, 0.07) };
                put(&mut pen, f, (p.0 + n.0 * v as f32).round() as i32, (p.1 + n.1 * v as f32).round() as i32, c);
            }
            d += 0.7;
        }
        d0 += gap;
        // The segment: a dark bronze carapace, bone ring plates at either
        // end, ribs, lamps along the flank.
        let mut d = d0;
        while d < d0 + 30.0 {
            let (p, tn) = at(d);
            let n = (-tn.1, tn.0);
            let x = d - d0;
            // (The carapace's back is the side facing up the screen.)
            let topside = if n.1 >= 0.0 { 1.0 } else { -1.0 };
            // (Its front ring a shield a block proud of the shell, as a
            // tunnel-boring machine's.)
            let half: i32 = if x < 3.0 { 13 } else { 12 };
            for v in -half..=half {
                let vv = v as f32;
                let side = vv * topside;
                let ring = x < 3.0 || x > 28.0;
                let rib = (x - 7.5).rem_euclid(7.5) < 1.0;
                let c = if v.abs() == half {
                    c3(OIL[1], 1.2)
                } else if ring {
                    grain(BONE, id, (d * 2.0) as i32, v)
                } else if v.abs() == 7 && (x - 15.0).abs() < 1.0 {
                    f.light(0.9)
                } else if rib {
                    c3(OIL[0], 1.6)
                } else if side > 6.0 {
                    grain(BRASS[2], id, (d * 2.0) as i32, v)
                } else if side > -4.0 {
                    grain(BRASS[3], id, (d * 2.0) as i32, v)
                } else {
                    c3(OIL[0], 2.0 + 0.6 * sh(id, (d * 2.0) as i32, v))
                };
                put(&mut pen, f, (p.0 + n.0 * vv).round() as i32, (p.1 + n.1 * vv).round() as i32, c);
            }
            d += 0.7;
        }
        d0 += 30.0;
    }

    // ---- The mouth: a cutterhead of lamprey tooth plates flaring from the
    // front, round the lopsided lensing hole. ----
    let (_, tn) = at(0.0);
    let fwd = tn;
    let n = (-tn.1, tn.0);
    let topside = if n.1 >= 0.0 { 1.0 } else { -1.0 };
    let spin = (t * 1.3).rem_euclid(1.0);
    let mut d = -3.0f32;
    while d < 7.0 {
        let p = (-fwd.0 * d, -fwd.1 * d);
        // The rim flares wider toward the front.
        let half = 12.0 + (3.0 - d).max(0.0) * 0.8;
        let mut v = -half;
        while v <= half {
            let q = (p.0 + n.0 * v, p.1 + n.1 * v);
            let side = v * topside;
            // The hole: off-centre (lopsided), ragged.
            let jag = 1.5 * sh(id ^ 0x40, (v * 1.3) as i32, (d * 1.3) as i32);
            let hole_r = 7.5 + jag - (d - 2.0).max(0.0) * 1.2;
            let off = side - 2.5;
            let c = if d > -1.0 && off.abs() < hole_r {
                // The crescent of lensed light along one side of the hole.
                let edge = if off > hole_r - 1.6 { 1.0 } else if off > hole_r - 2.6 { 0.4 } else { 0.0 };
                sky(f, id, (v * 1.5) as i32, (d * 1.5 + t * 3.0) as i32, edge)
            } else if d < -1.0 {
                // Hooked STEEL teeth round the rim, turning; gaps between.
                let k = ((v / 3.0 + spin * 2.0).rem_euclid(1.0) < 0.55) as i32;
                if k == 0 { [0.0; 4] } else { grain(STEEL[0], id, v as i32, d as i32) }
            } else if v.abs() > half - 2.0 {
                // The rim's bone plates, OIL in their seams.
                if ((v / 3.0 + spin * 2.0).rem_euclid(1.0)) < 0.15 { c3(OIL[0], 1.6) } else { grain(BONE, id, v as i32, d as i32) }
            } else if sh(id ^ 0x7EE, (v * 1.4) as i32, (d * 1.4) as i32) < 0.3 {
                // The lamprey's rows of teeth in its gum.
                grain(BONE, id ^ 9, v as i32, d as i32)
            } else {
                lin(0.34, 0.1, 0.09)
            };
            // (Alpha 0: a gap between the turning teeth.)
            if c[3] > 0.0 {
                put(&mut pen, f, q.0.round() as i32, q.1.round() as i32, c);
            }
            v += 0.7;
        }
        d += 0.7;
    }
    // Rubble drawn in: pieces ahead of the mouth sliding into the hole.
    if rg.state == 1 || rg.state == 2 {
        let k = (rg.b / 80.0).clamp(0.3, 1.0);
        for i in 0..(30.0 * k) as i32 {
            let s = sh(id, i, 61);
            let ph = (t * 1.1 + s * 9.0).rem_euclid(1.0);
            let dd = -10.0 + ph * 9.0;
            let vv = (sh(id, i, 62) - 0.5) * 22.0 * (1.0 - ph) + 2.5 * topside;
            let q = (-fwd.0 * dd + n.0 * vv, -fwd.1 * dd + n.1 * vv);
            put(&mut pen, f, q.0.round() as i32, q.1.round() as i32, rubble(id, i));
        }
    }
    drop(pen);

    // ---- The exit, over the flock: a lopsided hole held by four claws from
    // one side, rubble pouring out of it. ----
    if !descending && !leaving {
        let e_t = (f.now - rg.since).max(0.0) as f32;
        let ex = to_body(rg.mark);
        // It opens over 2 s once the worm is in.
        let open = if rg.state == 1 { (e_t / 2.0).clamp(0.0, 1.0) } else { 1.0 };
        let (ewx, ewy) = f.world(ex.0 * f.face, ex.1);
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(ewx, ewy), f.half, f.angle);
        let (ru, rw) = (15.0 * open, 10.0 * open);
        if open > 0.05 {
            for du in -18..=18 {
                for dw in -13..=13 {
                    let (x, y) = (du as f32, dw as f32 - 0.25 * du as f32);
                    let jag = 0.18 * sh(id ^ 0xE1, du, dw);
                    let r = (x / ru.max(0.5)).powi(2) + (y / rw.max(0.5)).powi(2);
                    if r > 1.0 + jag {
                        continue;
                    }
                    // Inside: the rock its mouth is eating, rushing past; a
                    // crescent of lensed light on the claws' far side.
                    let c = if r > 0.72 && du > 0 {
                        f.light(1.1)
                    } else if r > 0.8 {
                        lin(0.03, 0.03, 0.04)
                    } else {
                        let n = dw + (t * 14.0) as i32;
                        if sh(id ^ 0x77, du, n) < 0.7 { rubble(id, du * 31 + n) } else { lin(0.08, 0.07, 0.06) }
                    };
                    put(&mut pen, f, du, dw, c);
                }
            }
        }
        // The holder: a knot of carapace off to one side, its four claws
        // reaching round to grip the rim (a hand holding a lens).
        let knot = (-25, 12);
        for du in -6..=6 {
            for dw in -4..=4 {
                if du * du + dw * dw * 2 > 38 - (sh(id ^ 0x4E, du, dw) * 8.0) as i32 {
                    continue;
                }
                let c = if (du == 2 || du == 3) && dw == 1 { f.light(1.0) } else if dw >= 2 { grain(BONE, id, du, dw) } else if dw <= -3 { c3(OIL[0], 1.8) } else { grain(BRASS[3], id, du, dw) };
                put(&mut pen, f, knot.0 + du, knot.1 + dw, c);
            }
        }
        for (k, ang) in [100f32, 145.0, 190.0, 232.0].into_iter().enumerate() {
            let a = ang.to_radians();
            let rim = ((a.cos() * (ru + 1.0)).round() as i32, (a.sin() * (rw + 1.0) + 0.25 * a.cos() * ru).round() as i32);
            // A curved claw: out from the knot, bending round onto the rim.
            let mid = ((knot.0 + rim.0) / 2 - 2, (knot.1 + rim.1) / 2 + 3 - k as i32 * 2);
            let flex = ((t * 0.9 + k as f32 * 1.7).sin() * 0.7).round() as i32;
            let mid = (mid.0 + flex, mid.1);
            // (Bone, two blocks thick, dark at the joints.)
            for dd in 0..3 {
                let mut c = |i: usize, _: i32, _: i32| if i % 5 == 0 { c3(OIL[0], 1.7) } else { grain(BONE, id, k as i32, i as i32 + dd) };
                pen.line(((knot.0 as f32 * f.face) as i32, knot.1 + dd), ((mid.0 as f32 * f.face) as i32, mid.1 + dd), &mut c);
                pen.line(((mid.0 as f32 * f.face) as i32, mid.1 + dd), ((rim.0 as f32 * f.face) as i32, rim.1 + dd), &mut c);
            }
            // The hook over the rim.
            put(&mut pen, f, rim.0 + 1, rim.1, grain(STEEL[0], id, k as i32, 9));
        }
        // The waterfall: rubble falling out of the hole's lower lip.
        if open > 0.5 && rg.state == 1 {
            let k = (rg.b / 80.0).clamp(0.3, 1.0);
            for i in 0..(140.0 * k) as i32 {
                let s = sh(id, i, 71);
                let ph = (t * 0.55 + s * 13.0).rem_euclid(1.0);
                let du = ((sh(id, i, 72) - 0.5) * 14.0 * (0.5 + ph)).round() as i32;
                let dw = -(rw as i32) + 2 - (ph * ph * 72.0) as i32;
                put(&mut pen, f, du, dw, rubble(id, i));
                put(&mut pen, f, du + 1, dw, rubble(id, i + 3));
            }
        }
        drop(pen);
        if open > 0.5 && rg.state == 1 {
            crate::smoke::wisp(ewx, ewy - 10.0, f.now, 0.6, 0.0, 0.0);
        }
        if open > 0.05 {
            // The lensed light round its rim lights the pour.
            crate::fx::emit(ewx, ewy, 18.0, [f.lc[0] * 255.0, f.lc[1] * 255.0, f.lc[2] * 255.0], 0.8 * open);
        }
    }
}
