//! The necromancer, "the burying beetle" (docs/art-direction/2026-12-28-unit-
//! set/direction.md, lottery units; Nicrophorus): a 26 x 9 domed beetle. Its
//! elytra are a high black dome (OIL, a sheen arcing along it, a lighter rim at
//! the wing case's edge) crossed by two jagged PRIMER-orange bands with black
//! spots in them; they stop short of its tail, where the ribbed abdomen shows.
//! A round pronotum shield and a low head in front, orange-tipped clubbed
//! antennae, STEEL mandible clamps, six jointed legs (tucked in flight,
//! splayed and gripping on a weld). The spine of lit cells along the dome's
//! crest goes dark as the swarm's reserve it draws on runs down (the art
//! critic, 28 Dec: it was a flat banded brick).
//!
//! It flies fast and nose-first, dives onto a wreck, clamps on, and welds for
//! 1-2 s (the weld every rig shares, rigs.rs `draw_weld`); then the raise: the
//! wreck jolts up out of its dust, its weld seams glowing, unfolds into a
//! cutter's shape and flies stiffly to its flock trailing sparks (the
//! cinematic critic: too small a moment for a lottery win).
//!
//! The sim (dft-sim units/rig_necromancer.rs): state 1 looking, 2 diving,
//! 3 welding, 4 out of energy; `d` the reserve's fill; `pts` the wrecks in
//! flight, four points each (from, to, (t0, t1), (flock, 0)).

use super::*;
use crate::parts::{OIL, OIL_SHEEN, PRIMER, RUST, STEEL};

/// Spine cells along the crest (the reserve's gauge).
const SPINE: usize = 10;

/// The elytra's dome over the belly at u (blocks; u -11..5), 0 off it.
fn dome(u: i32) -> i32 {
    if !(-11..=5).contains(&u) {
        return 0;
    }
    let x = (u as f32 + 3.0) / 8.6;
    (1.5 + 6.2 * (1.0 - x * x).max(0.0).sqrt()).round() as i32
}

/// The pronotum shield (u 6..10) and the head (u 11..13) over the belly.
fn front(u: i32) -> i32 {
    match u {
        6 => 5,
        7..=9 => 5,
        10 => 4,
        11..=12 => 3,
        13 => 2,
        _ => 0,
    }
}

/// Whether (u, w) on the elytra is in one of its two orange bands (jagged, seeded), and
/// not one of the black spots in them.
fn band(id: u32, u: i32, w: i32) -> bool {
    // (Each band wavy: its middle wanders a block or two row by row, its width 2-3.)
    let on = |c0: f32, k: i32| {
        let c = c0 + 1.6 * ((w as f32) * 1.3 + k as f32 * 2.1).sin() + (sh(id ^ 0xBA, k, w) - 0.5) * 1.2;
        let half = 1.0 + 0.6 * sh(id ^ 0xBB, k, w);
        (u as f32 - c).abs() <= half
    };
    (on(-6.5, 1) || on(0.5, 2)) && w >= 2 && sh(id ^ 0xB5, u, w) > 0.16
}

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
    let bob = if rg.state == 1 || rg.state == 4 { ((f.now * 1.3 + id as f64).sin() * 1.0).round() as i32 } else { 0 };
    let angle = f.angle + pitch * face;
    // (Welding it sits on its legs over the wreck: the body 3 blocks up.)
    let lift = if welding { 3 } else { 0 };
    // (Welding, its clamps are over the wreck, the sim's point: the body drawn back that far.)
    let shift = if welding { -14 } else { 0 };
    let p = v.to_screen(f.x, f.y);
    let mut pen = Pen::new(&mut *pos, &mut *col, p, f.half, angle);
    let put = |pen: &mut Pen, u: i32, w: i32, c: [f32; 4]| pen.block((u + shift) as f32 * face, (w + bob + lift) as f32, c);
    let lit = (rg.d.clamp(0.0, 1.0) * SPINE as f32).ceil() as usize;
    let out = rg.state == 4;
    let t = f.now;

    // Legs: three pairs (the far three darker and a block back), jointed, tucked up under it in
    // flight, splayed and gripping the ground on a weld.
    for (k, hip) in [7, 2, -4].into_iter().enumerate() {
        for far in [true, false] {
            let lean = if k == 0 { 1 } else if k == 2 { -1 } else { 0 };
            let (knee, foot) = if welding {
                let grip = ((t * 5.0 + k as f64).sin() * 0.6).round() as i32;
                ((hip + lean * 2, -2), (hip + lean * 4 + grip, -lift - 2))
            } else {
                ((hip + lean, -1), (hip + lean * 2 - 1, -2))
            };
            let o = if far { -1 } else { 0 };
            let leg = if far { c3(OIL[1], 1.2) } else { grain(OIL[0], id, k as i32, 3) };
            let joint = if far { c3(OIL[1], 1.0) } else { grain(RUST[3], id, k as i32, 4) };
            let seg = |pen: &mut Pen, a: (i32, i32), b: (i32, i32)| {
                let (mut x, mut y) = a;
                for _ in 0..12 {
                    put(pen, x + o, y, if (x, y) == a { joint } else { leg });
                    if (x, y) == b {
                        break;
                    }
                    if (b.0 - x).abs() >= (b.1 - y).abs() { x += (b.0 - x).signum() } else { y += (b.1 - y).signum() }
                }
            };
            seg(&mut pen, (hip, 0), knee);
            seg(&mut pen, knee, foot);
            // (A spur at the foot: the beetle's spiny tarsus.)
            put(&mut pen, foot.0 + o + if lean >= 0 { 1 } else { -1 }, foot.1, leg);
        }
    }

    // The abdomen's tip, ribbed, under and behind the short elytra.
    for u in -14..=-10 {
        for w in 0..=(2 - (-10 - u) / 2).max(0) {
            let c = if (u + w) % 2 == 0 { grain(RUST[3], id, u, w) } else { lin(0.1, 0.07, 0.07) };
            put(&mut pen, u, w, c);
        }
    }
    // The belly's edge: dark sinew under the dome.
    for u in -11..=12 {
        put(&mut pen, u, 0, if u % 3 == 0 { grain(RUST[3], id, u, 0) } else { lin(0.09, 0.07, 0.08) });
    }
    // The elytra: the dome, its sheen arc, its rim, the two bands, the crest's spine.
    let mut crest: Vec<(i32, i32)> = Vec::new();
    for u in -11..=5 {
        let top = dome(u);
        for w in 1..=top {
            let from_top = top - w;
            let colour = if from_top == 0 {
                crest.push((u, w));
                continue;
            } else if w == 1 {
                // The wing case's rim, a step lighter, a sheen now and then.
                if sh(id ^ 5, u, w) < 0.25 { c3(OIL_SHEEN, 0.6) } else { c3(OIL[0], 1.9) }
            } else if from_top == 1 && sh(id, u, w) < 0.35 {
                // The sheen arcing along the dome, in patches.
                c3(OIL_SHEEN, 0.75 + 0.15 * sh(id ^ 3, u, w))
            } else if band(id, u, w) {
                grain(PRIMER[if from_top <= 2 { 0 } else { 1 + (sh(id, u, w) * 1.8) as usize }], id, u, w)
            } else if u == 5 {
                // The elytra's front edge against the shield.
                c3(OIL[1], 1.0)
            } else {
                grain(OIL[(sh(id, u, w) * 1.9) as usize], id, u, w)
            };
            put(&mut pen, u, w, colour);
        }
    }
    // Its spine of lit cells along the crest: lit from the head back, a dark cell for each tenth
    // of the reserve gone (none at all out of energy); the crest's ends are dark shell.
    let n = crest.len();
    let first = n.saturating_sub(SPINE) / 2;
    for (i, &(u, w)) in crest.iter().enumerate() {
        let k = i as i64 - first as i64;
        let c = if (0..SPINE as i64).contains(&k) {
            let k = SPINE - 1 - k as usize;
            if !out && SPINE - 1 - k < lit { f.light(0.9 + 0.1 * sh(id, k as i32, 9)) } else { c3(OIL[1], 1.6) }
        } else {
            c3(OIL_SHEEN, 0.7)
        };
        put(&mut pen, u, w, c);
    }
    // The pronotum shield and the head.
    for u in 6..=13 {
        let top = front(u);
        for w in 1..=top {
            let c = if w == top && u <= 10 { c3(OIL_SHEEN, 0.8) } else if u >= 11 && w == 2 && u == 12 { f.light(1.0) } else { grain(OIL[(sh(id ^ 7, u, w) * 1.9) as usize], id, u, w) };
            put(&mut pen, u, w, c);
        }
    }
    // Antennae: clubbed, orange-tipped, swept forward and up.
    for (k, (du, dw)) in [(0, 0), (1, 1), (2, 1), (3, 2)].into_iter().enumerate() {
        put(&mut pen, 12 + du, 3 + dw, if k == 3 { grain(PRIMER[0], id, 9, 9) } else { c3(OIL[0], 1.5) });
    }
    put(&mut pen, 16, 5, grain(PRIMER[1], id, 9, 8));
    // The mandible clamps: open and shut on a weld.
    let bite = if welding && (t * 6.0).fract() < 0.5 { 1 } else { 0 };
    put(&mut pen, 14, 1, grain(STEEL[1], id, 14, 1));
    put(&mut pen, 15, 1 - bite, grain(STEEL[0], id, 15, 1));
    put(&mut pen, 14, 0, grain(STEEL[2], id, 14, 0));
    put(&mut pen, 15, -bite, grain(STEEL[1], id, 15, 0));
    // The weld: an arc from the clamps down onto the wreck, the weld every rig shares.
    if welding {
        let flick = sh(id, (f.real_t * 30.0) as i32, 3);
        let on = flick > 0.15;
        let (s, c) = (angle as f64).sin_cos();
        let u0 = 15 + shift;
        let (u, w) = (u0 as f64 * face as f64, -1.0);
        let tip = (f.x + u * c - w * s, f.y + u * s + w * c);
        if on {
            draw_weld(&mut pen, (u0 as f32 * face, lift as f32), (0.0, -1.0), lift + 1, tip, flick);
        }
    }
    drop(pen);

    // The raised wrecks: each jolts up out of its dust (the first 0.6 s, its scrap unfolding
    // into a cutter's shape, sparks bursting), then flies stiffly home to its flock, its weld
    // seams cooling, trailing sparks.
    for w in rg.pts.chunks_exact(4) {
        let (from, to, (t0, t1)) = (w[0], w[1], w[2]);
        if f.now < t0 || f.now > t1 {
            continue;
        }
        let age = f.now - t0;
        let k = ((f.now - t0) / (t1 - t0).max(0.1)).clamp(0.0, 1.0);
        // Up off the ground first, then over to the flock: an arc.
        let e = k * k * (3.0 - 2.0 * k);
        let d = (to.0 - from.0).hypot(to.1 - from.1);
        let jolt = if age < 0.6 { 4.0 * (age / 0.6).sqrt() } else { 4.0 };
        let lift_m = jolt + (6.0 + d * 0.25) * (std::f64::consts::PI * k).sin();
        let px = from.0 + (to.0 - from.0) * e;
        let py = from.1 + (to.1 - from.1) * e;
        let rr = px.hypot(py).max(1.0);
        let (x, y) = (px + px / rr * lift_m, py + py / rr * lift_m);
        // Stiff: held at one tilt, jerking a step now and then (never smooth).
        let seed = (from.0 * 7.0 + from.1 * 13.0) as i32;
        let jerk = (age * 2.0).floor() as i32;
        let tilt = (sh(id, seed, jerk) - 0.5) * 0.6;
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(x, y), f.half, f.angle + tilt);
        let scrap = [150.0 / 255.0, 160.0 / 255.0, 175.0 / 255.0];
        let cool = (1.0 - age / 3.0).clamp(0.0, 1.0) as f32;
        let seam = |k: f32| -> [f32; 4] {
            // A weld seam cooling: FIRE's orange through red to the scrap's own grey.
            let c = crate::eships::FIRE[if k > 0.66 { 2 } else if k > 0.33 { 3 } else { 4 }];
            if k > 0.05 { c3(c, 1.0) } else { grain(scrap, id, seed, 5) }
        };
        // Its body: a crumpled lump at first, unfolding into a cutter (wings out) by 0.6 s.
        let open = (age / 0.6).clamp(0.0, 1.0);
        let body: &[(i32, i32, u8)] = &[(-1, 0, 0), (0, 0, 1), (1, 0, 0), (0, 1, 2), (-1, 1, 0), (1, 1, 3), (0, -1, 2)];
        for &(u, ww, kind) in body {
            let c = match kind {
                1 => seam(cool),
                2 => grain(scrap, id, seed + u, ww),
                3 => f.light(0.9),
                _ => c3(OIL[0], 1.4),
            };
            pen.block(u as f32, ww as f32, c);
        }
        if open > 0.5 {
            // The wings, unfolded: two scrap plates either side, a seam glowing at each root.
            for s in [-1.0f32, 1.0] {
                pen.block(2.0 * s, 1.0, seam(cool * 0.8));
                pen.block(3.0 * s, 1.0 + if open >= 1.0 { 1.0 } else { 0.0 }, grain(scrap, id, seed, 7 + s as i32));
            }
        }
        drop(pen);
        if age < 0.6 {
            // The jolt: sparks bursting off it, its light, a puff of the dust it lay in.
            let burst = (1.0 - age / 0.6) as f32;
            crate::fx::emit(x, y, 10.0, [255.0, 215.0, 150.0], 0.8 * burst);
            if sh(id, seed, (f.real_t * 25.0) as i32) < 0.6 {
                crate::fx::spark(x, y, 3, [255.0, 190.0, 80.0], 12.0);
            }
            crate::smoke::wisp(from.0, from.1, f.now, 1.4 * burst, (sh(id, seed, 2) - 0.5) as f64 * 2.0, 0.0);
        } else if cool > 0.0 {
            let q = sh(id, seed, (f.real_t * 20.0) as i32);
            crate::fx::emit(x, y, 5.0, [255.0, 200.0, 120.0], 0.5 * cool);
            if q < 0.3 {
                crate::fx::spark(x, y, 1, [255.0, 180.0, 80.0], 6.0);
            }
        }
    }
}
