//! The Eater of Worlds on screen (docs/art-direction/2026-12-28-unit-set/
//! direction.md): a worm of segments 24 blocks across and 24-34 long (each its
//! own), joined by wet sinew folds that stretch and bunch as a wave of pushes
//! runs down it (a tunnel-boring machine pushing off its segment ring), seen in
//! the rock of the cross-section along the path it bored. Its mouth is a
//! cutterhead of lamprey tooth plates round a lopsided lensing hole; it bites
//! (the plates close, every 1.4 s), and the rock ahead streams into the hole,
//! shrinking as it goes (the cinematic critic, 28 Dec: the mouth didn't
//! swallow).
//!
//! The exit hangs over the flock, held by four claws from one side (never a
//! ring), marked by what comes through it (the art director's answer 4; the art
//! critic: a green crescent rim and a static interior): its depth OIL, rubble
//! in the eaten rock's own colour (the sim's `d`) rushing toward the opening,
//! growing 1 to 3 blocks as it comes, and falling out; the claws' inner blocks
//! lit from inside in that colour; its edge flattened on the claws' side; a
//! pour at least a third of its width. It flares and pours thicker a moment
//! after each bite, so the meal is seen to come from the worm (the cinematic
//! critic: the two halves were never linked).

use super::*;
use crate::parts::{BRASS, OIL, RUST, STEEL, VERDI};

/// Bone, for the ring plates and the claws (a dull, dirty bone).
const BONE: [f32; 3] = [0.60, 0.56, 0.47];
/// The bite's period (s), and how long after a bite the exit flares (s).
const BITE_S: f64 = 1.4;
const FLARE_LAG_S: f64 = 0.3;

fn put(pen: &mut Pen, f: &Frame, u: i32, w: i32, c: [f32; 4]) {
    pen.block(u as f32 * f.face, w as f32, c);
}

/// The eaten rock's colour (the sim's `d`, 0xRRGGBB), a near-grey brown before it has eaten.
fn eaten(rg: &RigView) -> [f32; 3] {
    let p = rg.d.max(0.0) as u32;
    if p == 0 {
        return [0.42, 0.39, 0.35];
    }
    [((p >> 16) & 255) as f32 / 255.0, ((p >> 8) & 255) as f32 / 255.0, (p & 255) as f32 / 255.0]
}

/// A piece of broken rock in the eaten colour, its own shade, its fresh-broken faces a step
/// lighter than the rock it came from (so the meal reads against dark rock and black sky).
fn rubble(c: [f32; 3], id: u32, n: i32) -> [f32; 4] {
    c3(c, 1.0 + 0.5 * sh(id ^ 0x2C, n, 5))
}

/// How far into its bite it is (0 open .. 1 shut .. 0), and how hard the exit flares now (0-1).
fn bite(now: f64, id: u32) -> (f32, f32) {
    let off = sh(id, 1, 90) as f64 * BITE_S;
    let ph = ((now + off) / BITE_S).fract();
    let shut = if ph < 0.25 { (ph / 0.25) as f32 } else if ph < 0.45 { 1.0 - ((ph - 0.25) / 0.2) as f32 } else { 0.0 };
    let fp = ((now + off - FLARE_LAG_S) / BITE_S).fract();
    let flare = if fp < 0.35 { 1.0 - (fp / 0.35) as f32 } else { 0.0 };
    (shut, flare)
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

    // ---- The body: five segments, each its own length, the sinew between them stretching
    // and bunching in a wave from the mouth back (each push moves it on). ----
    let mut d0 = 7.0f32;
    for i in 0..5 {
        let ph = (t * 0.45 - i as f32 * 0.17).rem_euclid(1.0);
        let gap = 1.5 + 3.0 * (ph * std::f32::consts::PI).sin().max(0.0);
        // The sinew in the gap: wet dark folds, a VERDI slick here and there, two thick tendons.
        let mut d = d0;
        while d < d0 + gap {
            let (p, tn) = at(d);
            let n = (-tn.1, tn.0);
            let fold = ((d - d0) * 1.4) as i32;
            for v in -10..=10 {
                let tendon = v == -6 || v == 5;
                let c = if tendon {
                    grain(RUST[2], id, i, v + fold)
                } else if sh(id ^ 0x51E, v, fold + i * 9) < 0.12 {
                    grain(VERDI[2], id, v, fold)
                } else if (v + fold) % 3 == 0 {
                    grain(RUST[3], id, v, fold)
                } else {
                    c3(OIL[0], 1.5 + 0.5 * sh(id, v, fold))
                };
                put(&mut pen, f, (p.0 + n.0 * v as f32).round() as i32, (p.1 + n.1 * v as f32).round() as i32, c);
            }
            d += 0.7;
        }
        d0 += gap;
        // The segment: a dark bronze carapace, dirty bone ring plates at either end (ragged),
        // ribs at its own spacing, lamps along the flank.
        let seg = 24.0 + 10.0 * sh(id ^ 0x5E6, i, 0);
        let rib_at = 5.5 + 3.0 * sh(id ^ 0x5E6, i, 1);
        let mut d = d0;
        while d < d0 + seg {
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
                let ragged = 2.0 + 1.5 * sh(id ^ 0x7A6, i * 31 + v, 0);
                let ring = x < ragged || x > seg - ragged;
                let rib = (x - rib_at).rem_euclid(rib_at + 1.5) < 1.0 && x > 4.0 && x < seg - 4.0;
                let c = if v.abs() == half {
                    c3(OIL[1], 1.2)
                } else if ring {
                    // (Dirty bone, caked dark in its pits: never a pale rung.)
                    if sh(id ^ 0xB0E, (d * 2.0) as i32, v) < 0.4 { grain(RUST[3], id, (d * 2.0) as i32, v) } else { c3(BONE, 0.62 + 0.14 * sh(id, (d * 2.0) as i32, v)) }
                } else if v.abs() == 7 && (x - seg * 0.5).abs() < 1.0 {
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
        d0 += seg;
    }

    // ---- The mouth: a cutterhead of lamprey tooth plates flaring from the front, round the
    // lopsided lensing hole; the plates close in on a bite. ----
    let col_e = eaten(rg);
    let (shut, flare) = bite(f.now, id);
    let working = rg.state == 1 || rg.state == 2;
    let (_, tn) = at(0.0);
    let fwd = tn;
    let n = (-tn.1, tn.0);
    let topside = if n.1 >= 0.0 { 1.0 } else { -1.0 };
    let spin = (t * 1.3).rem_euclid(1.0);
    let mut d = -3.0f32;
    while d < 7.0 {
        let p = (-fwd.0 * d, -fwd.1 * d);
        // The rim flares wider toward the front, closing in on a bite.
        let half = 12.0 + (3.0 - d).max(0.0) * (0.8 - 0.5 * shut);
        let mut v = -half;
        while v <= half {
            let q = (p.0 + n.0 * v, p.1 + n.1 * v);
            let side = v * topside;
            // The hole: off-centre (lopsided), ragged, a little smaller on a bite.
            let jag = 1.5 * sh(id ^ 0x40, (v * 1.3) as i32, (d * 1.3) as i32);
            let hole_r = 9.0 - 1.5 * shut + jag - (d - 2.0).max(0.0) * 1.2;
            let off = side - 2.5;
            let c = if d > -1.0 && off.abs() < hole_r {
                // Into the throat: OIL depth, the eaten rock (its fresh-broken faces a step lighter)
                // streaking in, down the throat and away.
                let n2 = (v * 1.5) as i32 + (d * 1.5 - t * 9.0) as i32 * 3;
                if sh(id ^ 0x5A7, (v * 1.5) as i32, (d * 1.5 - t * 9.0) as i32) < 0.3 && working { c3(col_e, 1.15 + 0.35 * sh(id, n2, 3)) } else { c3(OIL[1], 0.8) }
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
                grain(RUST[3], id, v as i32, d as i32)
            };
            // (Alpha 0: a gap between the turning teeth.)
            if c[3] > 0.0 {
                put(&mut pen, f, q.0.round() as i32, q.1.round() as i32, c);
            }
            v += 0.7;
        }
        d += 0.7;
    }
    // Swallowing: the broken rock ahead of the mouth (up to 20 m out) streams into the hole,
    // spiralling in and shrinking as it goes, faster on a bite.
    if working {
        let k = (rg.b / 80.0).clamp(0.4, 1.0);
        for i in 0..(48.0 * k) as i32 {
            let s = sh(id, i, 61);
            let ph = (t * (0.8 + 0.6 * shut) + s * 9.0).rem_euclid(1.0);
            let far = 1.0 - ph;
            let dd = -2.0 - 18.0 * far;
            let swirl = (sh(id, i, 62) - 0.5) * 2.0;
            let vv = swirl * 20.0 * far + 2.5 * topside + (ph * 6.0 + s * 9.0).sin() * 2.0 * far;
            let q = (-fwd.0 * dd + n.0 * vv, -fwd.1 * dd + n.1 * vv);
            let (qu, qw) = (q.0.round() as i32, q.1.round() as i32);
            // (Fresh-broken, a step lighter than the rock it came from, so it reads against it.)
            let piece = c3(col_e, 1.15 + 0.35 * sh(id, i, 63));
            put(&mut pen, f, qu, qw, piece);
            if far > 0.45 {
                // (Bigger far out: 2 x 2, then 1 as it is drawn in.)
                put(&mut pen, f, qu + 1, qw, piece);
                put(&mut pen, f, qu, qw + 1, c3(col_e, 0.8));
                put(&mut pen, f, qu + 1, qw + 1, piece);
            }
        }
    }
    drop(pen);

    // ---- The exit, over the flock: a lopsided hole held by four claws from one side, the
    // eaten rock coming through it and pouring out. ----
    if !descending && !leaving {
        let e_t = (f.now - rg.since).max(0.0) as f32;
        let ex = to_body(rg.mark);
        // It opens over 2 s once the worm is in.
        let open = if rg.state == 1 { (e_t / 2.0).clamp(0.0, 1.0) } else { 1.0 };
        let pouring = open > 0.5 && rg.state == 1 && rg.b > 0.0;
        let (ewx, ewy) = f.world(ex.0 * f.face, ex.1);
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(ewx, ewy), f.half, f.angle);
        let (ru, rw) = (15.0 * open, 10.0 * open);
        // (Its shape: an ellipse leaning a little, flattened on the claws' side (du < 0).)
        let inside = |du: i32, dw: i32| -> f32 {
            let x = du as f32 * if du < 0 { 1.35 } else { 1.0 };
            let y = dw as f32 - 0.25 * du as f32;
            (x / ru.max(0.5)).powi(2) + (y / rw.max(0.5)).powi(2)
        };
        if open > 0.05 {
            for du in -18..=18 {
                for dw in -13..=13 {
                    let jag = 0.14 * sh(id ^ 0xE1, du, dw);
                    let r = inside(du, dw);
                    if r > 1.0 + jag {
                        continue;
                    }
                    // Its edge a dark lip; inside, OIL depth, lit from deep in by what comes
                    // through, brighter for a moment after each bite.
                    let c = if r > 0.86 { c3(OIL[0], 1.3) } else if r < 0.35 * flare { c3(col_e, 0.45 + 0.3 * flare) } else { c3(OIL[1], 0.9 + 0.3 * (1.0 - r)) };
                    put(&mut pen, f, du, dw, c);
                }
            }
            // The eaten rock rushing at the opening: each piece from deep in the middle out toward
            // the lower lip, growing 1 to 3 blocks as it comes (steady motion, never static).
            if pouring {
                let n_in = (40.0 * (0.6 + 0.6 * flare)) as i32;
                for i in 0..n_in {
                    let s = sh(id, i, 75);
                    let ph = (t * 0.9 + s * 7.0).rem_euclid(1.0);
                    let a = std::f32::consts::PI * (1.15 + 0.7 * sh(id, i, 76)) + 0.3 * (s - 0.5);
                    let rad = ph * 0.9;
                    let (pu, pw) = ((a.cos() * ru * rad).round() as i32, (a.sin() * rw * rad + 0.25 * a.cos() * ru * rad).round() as i32);
                    let size = 1 + (ph * 2.99) as i32;
                    for bu in 0..size {
                        for bw in 0..size.min(2) {
                            if inside(pu + bu, pw - bw) < 0.95 {
                                put(&mut pen, f, pu + bu, pw - bw, rubble(col_e, id, i * 3 + bu));
                            }
                        }
                    }
                }
            }
        }
        // The holder: a knot of carapace off to one side, its four claws reaching round to grip
        // the rim (a hand holding a lens), each claw's inner block lit from the hole.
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
        let glow = 0.55 + 0.45 * flare;
        let mut hooks = Vec::new();
        for (k, ang) in [100f32, 145.0, 190.0, 232.0].into_iter().enumerate() {
            let a = ang.to_radians();
            let flat = if a.cos() < 0.0 { 1.0 / 1.35 } else { 1.0 };
            let rim = ((a.cos() * (ru * flat + 1.0)).round() as i32, (a.sin() * (rw + 1.0) + 0.25 * a.cos() * ru * flat).round() as i32);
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
            // The hook over the rim, its inner block lit by what comes through.
            put(&mut pen, f, rim.0 + 1, rim.1, grain(STEEL[0], id, k as i32, 9));
            if open > 0.3 {
                put(&mut pen, f, rim.0 + 2, rim.1, c3(col_e, 0.8 + 0.5 * glow));
            }
            hooks.push(rim);
        }
        // The waterfall: rubble falling out of the hole's lower lip, at least a third of its
        // width, thicker for a moment after each bite.
        if pouring {
            let k = (rg.b / 80.0).clamp(0.4, 1.0) * (0.7 + 0.6 * flare);
            for i in 0..(170.0 * k) as i32 {
                let s = sh(id, i, 71);
                let ph = (t * 0.55 + s * 13.0).rem_euclid(1.0);
                let du = ((sh(id, i, 72) - 0.5) * 12.0 * (1.0 + 0.8 * ph)).round() as i32 - 2;
                let dw = -(rw as i32) + 3 - (ph * ph * 72.0) as i32;
                put(&mut pen, f, du, dw, rubble(col_e, id, i));
                put(&mut pen, f, du + 1, dw, rubble(col_e, id, i + 3));
                if s < 0.4 {
                    put(&mut pen, f, du, dw - 1, rubble(col_e, id, i + 7));
                }
            }
        }
        drop(pen);
        if pouring {
            let (px, py) = f.world(-2.0 * f.face, -rw + 3.0);
            crate::smoke::wisp(px, py - 20.0, f.now, 0.5 + 0.5 * flare, 0.0, 0.0);
        }
        if open > 0.3 {
            // The claws lit from inside, tinted by what pours through (its hue at full light),
            // flaring after each bite; and the hole's own light on the pour.
            let m = col_e[0].max(col_e[1]).max(col_e[2]).max(0.05);
            let tint = [col_e[0] / m * 235.0, col_e[1] / m * 235.0, col_e[2] / m * 235.0];
            for h in &hooks {
                let (hx, hy) = f.world((ex.0 + h.0 as f32 + 2.0) * f.face, ex.1 + h.1 as f32);
                crate::fx::emit(hx, hy, 10.0, tint, 0.4 * glow * open);
            }
            crate::fx::emit(ewx, ewy, 16.0, tint, (0.15 + 0.45 * flare) * open);
        }
    }
}
