//! The siphon, "the proboscis" (docs/art-direction/2026-12-28-unit-set/
//! direction.md): a 40 x 18 abdomen of blue-black tank shells with an
//! OIL_SHEEN lip, swelling as it fills (its sight-glass seams show the fluid's
//! level), on six long jointed legs; a jointed proboscis of overlapping
//! sheath plates (never a bar) bending at every joint down into the liquid,
//! bulges of the fluid's colour travelling up it. Over the air its tip opens
//! into a three-lobed grille and haze streams into it. Full, a loose stream
//! of its couriers carries the load up to the mother swarm.
//!
//! Elite: raised armour along its back with a lit STEEL lip, refit plates,
//! BRASS collars, a second lamp, and the fix: a second proboscis.
//! Overclocked (LUNG): the graft on its back, TEMPER round it, a filament to
//! the proboscis's root, and gill slits along the abdomen that gape on its
//! surges while the wind streams into them.

use super::*;
use crate::parts::{BRASS, OIL, OIL_SHEEN, PRIMER, STEEL};

fn put(pen: &mut Pen, f: &Frame, u: i32, w: i32, c: [f32; 4]) {
    pen.block(u as f32 * f.face, w as f32, c);
}

/// A world point in its own frame (front at +u, w up; m).
fn local(f: &Frame, p: (f64, f64)) -> (f32, f32) {
    let (dx, dy) = (p.0 - f.x, p.1 - f.y);
    let (s, c) = (f.angle as f64).sin_cos();
    (((dx * c + dy * s) as f32) * f.face, (-dx * s + dy * c) as f32)
}

/// Blue-black hull steps, darkest first.
const HULL: [[f32; 3]; 4] = [[0.05, 0.06, 0.09], [0.11, 0.13, 0.19], [0.18, 0.21, 0.28], [0.27, 0.31, 0.39]];

fn fluid_rgb(d: f32) -> [f32; 3] {
    let v = d.max(0.0) as u32;
    if v == 0 {
        return [0.30, 0.42, 0.60];
    }
    [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let elite = rg.tier != Tier::Normal;
    let oc = rg.tier == Tier::Overclocked;
    let g = graft_state(rg, f.now);
    let flying = matches!(rg.state, dft_sim::swarm::RIG_DESCEND | dft_sim::swarm::RIG_LEAVE | 2);
    let drinking = rg.state == 3 || rg.state == 4;
    let air = rg.c > 0.5;
    let t = f.now as f32;
    let (ju, jw) = (g.shudder.0 as i32, g.shudder.1 as i32);
    let fill = rg.a.clamp(0.0, 1.0);
    // The ground's rise under it, tail to head over 30 m (the sim's note).
    let rise = rg.pts.iter().find(|p| p.0 < -1.5).map_or(0.0, |p| p.1 as f32);
    let fluid = fluid_rgb(rg.d);
    // The abdomen: its belly `lift` over the ground on its legs (folded up in flight).
    let lift = if flying { 3 } else { 7 };
    let swell = (fill * 6.0).round() as i32;
    let height = 11 + swell;
    let raise = if elite { 2 } else { 0 };
    // Its shells: from the tail (-20) to the thorax (+12), each 6-7 long.
    let shells: [(i32, i32); 5] = [(-20, -14), (-13, -7), (-6, 0), (1, 6), (7, 12)];
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
    let gc = (-6.0f32, (lift + height + raise) as f32 - 1.0);
    let temper = |u: i32, w: i32| -> Option<[f32; 4]> {
        if !oc {
            return None;
        }
        let d = ((u as f32 - gc.0).powi(2) + (w as f32 - gc.1).powi(2)).sqrt();
        temper_at(d, g.bloom * 0.55, id, u, w).map(|c| grain(c, id, u, w))
    };

    // Legs: six, long and jointed, two blocks of sinew to the knee, one to the foot.
    for (k, hip) in [-14, -8, -2, 3, 8, 12].into_iter().enumerate() {
        let far = k % 2 == 1;
        let step = if rg.state == 2 { ((t * 4.0 + k as f32 * 1.7).sin() * 3.0) as i32 } else { 0 };
        let spread = if k < 3 { -1 } else { 1 } * (3 + k as i32 % 3);
        let knee = (hip + spread + step, lift + 5 + if flying { -2 } else { 0 });
        let fu = hip + spread * 2 + step;
        let foot = (fu, if flying { lift - 2 } else { (rise * fu as f32 / 30.0).round() as i32 });
        let dark = if far { 0.7 } else { 1.0 };
        pen.line(((hip as f32 * f.face) as i32 + ju, lift + 1 + jw), ((knee.0 as f32 * f.face) as i32 + ju, knee.1 + jw), |_, _, _| lin(0.09 * dark, 0.09 * dark, 0.11 * dark));
        pen.line(((knee.0 as f32 * f.face) as i32 + ju, knee.1 + jw), ((foot.0 as f32 * f.face) as i32 + ju, foot.1 + jw), |i, _, _| if i == 0 { c3(OIL_SHEEN, 0.8 * dark) } else { lin(0.12 * dark, 0.12 * dark, 0.14 * dark) });
    }

    // The abdomen: shell by shell, each a stepped lozenge, the seams between
    // them sight-glasses showing the fluid up to its level.
    let level = lift + 1 + ((height - 2) as f32 * fill).round() as i32;
    // (Highest in the middle, the tail tapering, the thorax lower: an abdomen, not a box.)
    let crown = [height - 4, height - 1, height, height - 1, height - 4];
    let shell_top = |si: usize, u: i32| -> i32 {
        let (u0, u1) = shells[si];
        let mid = (u0 + u1) as f32 * 0.5;
        let half = (u1 - u0) as f32 * 0.5 + 0.5;
        let x = (u as f32 - mid) / half;
        lift + crown[si] - (x * x * 2.2).round() as i32
    };
    for (si, &(u0, u1)) in shells.iter().enumerate() {
        let mid = (u0 + u1) as f32 * 0.5;
        let half = (u1 - u0) as f32 * 0.5 + 0.5;
        for u in u0..=u1 {
            let x = (u as f32 - mid) / half;
            let edge = u == u0 || u == u1;
            let top = shell_top(si, u);
            let bottom = lift + 1 + (x * x * 1.6).round() as i32 + if si == 0 { 2 } else { 0 };
            let armour = elite && si < 4;
            for w in bottom..=top + if armour { raise } else { 0 } {
                let colour = if let Some(c) = temper(u, w) {
                    c
                } else if armour && w == top + raise {
                    // The Elite's raised armour, its lit lip.
                    grain(STEEL[0], id, u, w)
                } else if armour && w > top {
                    if refit_plate(id, u, w) { grain(PRIMER[1], id, u, w) } else { grain(HULL[2], id, u, w) }
                } else if w == top {
                    // The shell's lip: an oil sheen.
                    c3(OIL_SHEEN, 0.9 + 0.2 * sh(id, u, w))
                } else if w <= bottom + 1 || edge {
                    grain(HULL[0], id, u, w)
                } else if w >= top - 2 {
                    grain(HULL[3], id, u, w)
                } else if w >= top - 4 {
                    grain(HULL[2], id, u, w)
                } else if elite && refit_plate(id, u, w) {
                    grain(PRIMER[2], id, u, w)
                } else {
                    grain(HULL[1 + (sh(id, u, w) * 1.7) as usize], id, u, w)
                };
                put(&mut pen, f, u + ju, w + jw, colour);
            }
        }
    }
    // The seams between the shells: sight-glasses, the fluid up to its level.
    for si in 1..shells.len() {
        let su = shells[si].0;
        let top = shell_top(si - 1, su - 1).min(shell_top(si, su)) - 2;
        for w in lift + 3..=top {
            let colour = if w <= level {
                let wave = ((t * 1.3 + su as f32 * 0.4).sin() * 0.5 + 0.5) * 0.12;
                c3(fluid, 0.8 + wave + if w == level { 0.3 } else { 0.0 })
            } else {
                c3(OIL[1], 1.0)
            };
            put(&mut pen, f, su + ju, w + jw, colour);
        }
        if elite {
            put(&mut pen, f, su + ju, top + 1 + jw, c3(BRASS[1], 1.0));
        }
    }
    // The thorax and head at the front, where the proboscis roots, and its eye.
    for u in 13..=19 {
        let top = lift + 9 - (u - 13) / 2;
        for w in lift + 2..=top {
            let colour = if w == top { c3(OIL_SHEEN, 1.0) } else { grain(HULL[1 + (u + w) as usize % 2], id, u, w) };
            put(&mut pen, f, u + ju, w + jw, colour);
        }
    }
    put(&mut pen, f, 17 + ju, lift + 6 + jw, f.light(1.0));
    put(&mut pen, f, 18 + ju, lift + 6 + jw, f.light(1.0));
    if elite {
        // The second lamp group, on the tail.
        put(&mut pen, f, -18 + ju, lift + height - 4 + jw, f.light(0.9));
        put(&mut pen, f, -17 + ju, lift + height - 4 + jw, f.light(0.9));
    }

    // LUNG's gills: slits along the abdomen that gape on a surge, lit inside.
    if oc {
        let gape = if g.surging { 2 } else if rg.mood == 2 { 0 } else { 1 };
        for k in 0..5 {
            let u = -16 + k * 6 + (sh(id, k, 9) * 2.0) as i32;
            for w in lift + 3..lift + height - 3 {
                for du in 0..gape.max(1) {
                    let colour = if gape == 0 { c3(OIL[0], 1.2) } else if du == 0 { c3(crate::parts::VERDI[2], 0.8 + 0.3 * g.light) } else { c3(VAT[2], 0.6 + 0.4 * g.light) };
                    put(&mut pen, f, u + du + ju, w + jw, colour);
                }
            }
        }
    }

    // The proboscis(es): from the root to the tip, sheath plates bending at each joint.
    let root = (20, lift + 6);
    let tips: Vec<(f64, f64)> = if drinking {
        let mut v = vec![rg.mark];
        if elite {
            v.push(rg.goal);
        }
        v
    } else {
        Vec::new()
    };
    let mut tip_points = Vec::new();
    for (k, tip) in tips.iter().enumerate() {
        let (tu, tw) = local(f, *tip);
        let r0 = if k == 0 { root } else { (18, lift + 8) };
        let n = proboscis(&mut pen, f, rg, (r0.0 + ju, r0.1 + jw), (tu, tw), k as u32, fluid, elite, air);
        tip_points.push(n);
    }
    if !drinking {
        // Folded under the head while it flies or looks.
        for i in 0..12 {
            let (u, w) = (19 - i / 3, lift + 4 - i % 3 / 2 - i / 6);
            put(&mut pen, f, u + ju, w + jw, if i % 4 == 0 { c3(OIL_SHEEN, 0.8) } else { grain(HULL[2], id, u, i) });
        }
    }

    if oc {
        draw_graft(&mut pen, f, &g, id, gc.0 as i32 - 2 + ju, gc.1 as i32 - 1 + jw, 5);
        draw_filament(&mut pen, f, &g, (gc.0 as i32 + 3, gc.1 as i32 + 1), (root.0 - 1, root.1 + 2));
    }
    drop(pen);

    // Over the air: haze streaming into the open grille(s).
    if drinking && air {
        for &(tu, tw) in &tip_points {
            let (x, y) = f.world(tu * f.face, tw);
            let h = sh(id, (t * 7.0) as i32, 3);
            let (ox, oy) = ((h as f64 - 0.5) * 16.0, 6.0 + h as f64 * 6.0);
            let (sx, sy) = f.world((tu + ox as f32) * f.face, tw + oy as f32);
            let out = ((x - sx) * 0.6, (y - sy) * 0.6);
            crate::smoke::pour_full(sx, sy, 0.0, 0.0, out, 1.0, 0.004, 0.0, 1.0);
        }
    }
    // LUNG on a surge: the wind pours in from both sides along the ground (an amount a frame:
    // a rate times the frame's time).
    if oc && g.surging {
        for side in [-1.0f32, 1.0] {
            let d = 18.0 + 14.0 * sh(id, (t * 5.0) as i32, side as i32);
            let (sx, sy) = f.world(side * d, 2.0);
            let (gx, gy) = f.world(0.0, (lift + 6) as f32);
            crate::smoke::pour_full(sx, sy, 0.5, 0.0, ((gx - sx) * 1.6, (gy - sy) * 1.6), 1.0, 0.012, 0.0, 0.9);
        }
    }

    // Its couriers carrying a load up: a loose stream from its back to the mother swarm.
    let unloading = rg.state == 4;
    if unloading {
        let s = (f.now - rg.since) as f32;
        let from = f.world(-4.0 * f.face, (lift + height + 2) as f32);
        let to = rg.mother;
        let n = 44;
        for i in 0..n {
            let j = i as f32 / n as f32;
            // (Each leaves after the one before it, on its own speed; none before 0 s.)
            let ph = s * (0.22 + 0.06 * sh(id, i, 21)) - j * 1.3;
            if ph <= 0.0 {
                continue;
            }
            let ph = ph.fract() as f64;
            let off = (sh(id, i, 22) as f64 - 0.5) * 8.0 + 10.0 * (ph * std::f64::consts::PI).sin() * if i % 2 == 0 { 1.0 } else { -0.6 };
            let p = (from.0 + (to.0 - from.0) * ph, from.1 + (to.1 - from.1) * ph);
            let rr = (p.0 * p.0 + p.1 * p.1).sqrt().max(1.0);
            let q = (p.0 - p.1 / rr * off, p.1 + p.0 / rr * off);
            let mut cp = Pen::new(&mut *pos, &mut *col, v.to_screen(q.0, q.1), f.half, f.angle);
            for (cu, cw) in [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0)] {
                cp.block(cu, cw, lin(0.2, 0.21, 0.25));
            }
            cp.block(0.0, -1.0, c3(fluid, 1.0));
            cp.block(1.0, -1.0, c3(fluid, 0.85));
            cp.block(2.0, 0.0, f.light(0.9));
        }
    }
}

/// One proboscis from `root` (body coords) to the tip (body coords, m): a
/// sagging arch through 3-5 joints, each segment overlapping sheath plates 3
/// wide, a darker knuckle at each joint (BRASS on the Elite), bulges of the
/// fluid climbing it, and its tip: a stylet into the liquid, or the grille.
/// Where its tip was drawn.
#[allow(clippy::too_many_arguments)]
fn proboscis(pen: &mut Pen, f: &Frame, rg: &RigView, root: (i32, i32), tip: (f32, f32), k: u32, fluid: [f32; 3], elite: bool, air: bool) -> (f32, f32) {
    let id = rg.id ^ (k * 0x9E1);
    let t = f.now as f32;
    let (r0, r1) = (root.0 as f32, root.1 as f32);
    let (du, dw) = (tip.0 - r0, tip.1 - r1);
    let span = (du * du + dw * dw).sqrt().max(4.0);
    // (The tip a little short of the surface for the stylet to dip.)
    let tip_end = if air { tip } else { (tip.0, tip.1 + 2.0) };
    // The arch: up and out from the root, then down to the tip, with a
    // slow seeded sway (never periodic: two rates).
    let sway = ((t * 0.7 + k as f32).sin() * 0.6 + (t * 0.31 + 2.0).sin() * 0.4) * 2.0;
    let knee = (r0 + du * 0.45, r1.max(tip_end.1) + span * 0.28 + 4.0 + sway);
    // Joints: every 8-12 blocks along the arch, each a corner (the plates straight between).
    let n_seg = ((span / 10.0).round() as usize).clamp(3, 7);
    let mut joints = Vec::with_capacity(n_seg + 1);
    for i in 0..=n_seg {
        let s = i as f32 / n_seg as f32;
        let (p, q, z) = ((1.0 - s) * (1.0 - s), 2.0 * (1.0 - s) * s, s * s);
        let mut j = (p * r0 + q * knee.0 + z * tip_end.0, p * r1 + q * knee.1 + z * tip_end.1);
        if i > 0 && i < n_seg {
            // (Each joint kinked off the smooth curve: it bends at joints, it doesn't curve.)
            j.1 += (sh(id, i as i32, 5) - 0.5) * 2.5;
        }
        joints.push(j);
    }
    let total: f32 = joints.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum();
    // Bulges: one every 1-2 s climbing from tip to root (faster the more it drinks).
    let drink = (rg.b / 8.0).clamp(0.3, 2.0);
    let period = 1.6 / drink;
    let mut along = 0.0f32;
    for (si, w) in joints.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let l = (b.0 - a.0).hypot(b.1 - a.1).max(0.5);
        let (nx, ny) = (-(b.1 - a.1) / l, (b.0 - a.0) / l);
        let steps = (l * 2.0).ceil() as i32;
        // Plates 3 wide near the root, 2 toward the tip.
        let half = if (si as f32) < n_seg as f32 * 0.5 { 1.5 } else { 1.0 };
        for st in 0..=steps {
            let s = st as f32 / steps as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
            let d_along = along + l * s;
            // Climbing from the tip: its place along, the tip at 0.
            let from_tip = total - d_along;
            let wave = (t / period).fract();
            let bulge_at = wave * total;
            let bulge = (from_tip - bulge_at).abs() < 2.0 && rg.b > 0.0;
            let plate = ((d_along / 4.0) as i32) % 2;
            let lip = (d_along % 4.0) < 0.6;
            let hw = half + if bulge { 1.0 } else { 0.0 };
            let mut o = -hw;
            while o <= hw + 0.01 {
                let (u, ww) = ((x + nx * o).round() as i32, (y + ny * o).round() as i32);
                let edge = (o - hw).abs() < 0.3;
                let colour = if bulge && o.abs() <= hw - 0.4 {
                    c3(fluid, 1.05)
                } else if lip {
                    // The plate's overlapping lip: an oil sheen.
                    c3(OIL_SHEEN, 1.25)
                } else if edge && o < 0.0 {
                    grain(HULL[0], id, u, ww)
                } else if edge {
                    grain(HULL[3], id, u, ww)
                } else {
                    grain(HULL[1 + plate as usize], id, u, ww)
                };
                pen.block(u as f32 * f.face, ww as f32, colour);
                o += 0.5;
            }
        }
        // The knuckle at the joint.
        let (ku, kw) = (b.0.round() as i32, b.1.round() as i32);
        if si + 1 < joints.len() - 1 {
            for (eu, ew) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                pen.block((ku + eu) as f32 * f.face, (kw + ew) as f32, if elite { c3(BRASS[1], 1.0) } else { c3(OIL[0], 1.6) });
            }
        }
        along += l;
    }
    let (tu, tw) = (tip_end.0.round() as i32, tip_end.1.round() as i32);
    if air {
        // The grille: three lobes opened round the tip.
        for (lu, lw) in [(-1, 1), (0, 1), (1, 1), (-2, 2), (0, 2), (2, 2), (-3, 3), (0, 3), (3, 3)] {
            let c = if (lu as i32).abs() == 0 { c3(STEEL[2], 1.0) } else { c3(STEEL[1], 0.9 + 0.2 * sh(id, lu, lw)) };
            pen.block((tu + lu) as f32 * f.face, (tw + lw) as f32, c);
        }
    } else {
        // The stylet: into the liquid, its tip lit by the fluid.
        for d in 0..4 {
            pen.block(tu as f32 * f.face, (tw - d) as f32, if d == 3 { c3(fluid, 1.2) } else { c3(STEEL[2], 0.9) });
        }
    }
    (tu as f32, tw as f32)
}
