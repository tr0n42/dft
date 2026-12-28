//! The tiller, "the Mole-cricket plough" (docs/art-direction/2026-12-28-unit-
//! set/direction.md): 28 x 11 blocks, a domed PRIMER shield at the front over
//! two toothed STEEL shovel claws, four stepped RUST back plates behind, a
//! swarm-colour slit under the shield's lip, dust caked on top. It works with
//! the shield at the ground and the back raised, the claws scooping unevenly
//! left and right; it lurches between spots, the back plates trailing.
//!
//! Elite (the seam-follower): the back armour raised 2 with a lit STEEL lip,
//! refit plates, BRASS collars, a second lamp, the snout under the claws.
//! Overclocked (RAMPAGE): the graft on its back, TEMPER round it, a filament
//! to the claws; the claws scoop twice as fast on a surge.

use super::*;
use crate::parts::{BRASS, PRIMER, RUST, STEEL, TEMPER};

fn put(pen: &mut Pen, f: &Frame, u: i32, w: i32, c: [f32; 4]) {
    pen.block(u as f32 * f.face, w as f32, c);
}

pub fn draw(rg: &RigView, f: &Frame, _v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let elite = rg.tier != Tier::Normal;
    let oc = rg.tier == Tier::Overclocked;
    let g = graft_state(rg, f.now);
    let working = rg.state == 1;
    let flying = rg.state == dft_sim::swarm::RIG_DESCEND || rg.state == dft_sim::swarm::RIG_LEAVE;
    let t = f.now as f32;
    // (Elite: steadier; Overclocked: the claws race on a surge.)
    let rate = if g.surging { 2.2 } else if elite { 1.1 } else { 1.0 };
    let (ju, jw) = (g.shudder.0 as i32, g.shudder.1 as i32);
    // Raised at the back while it works; level as it lurches.
    let tilt = if working { 2 } else { 0 };
    // Its centre sits on the ground; lift it while flying (folded, claws in).
    let lift = if flying { 3 } else { 0 };
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
    // (Sunk into the back plates, breaking the line by 2-3 blocks: part of the body, not a box on it.)
    let graft_at = (-7, 3 + tilt + if elite { 2 } else { 0 });
    // (The Overclocked tint is the infection's heat streaks now, drawn with its veins below: no disc;
    // docs/art-direction/2026-12-28-unit-set/answers.md.)
    let temper = |_u: i32, _w: i32| -> Option<[f32; 4]> { None };

    // Legs: three short sinew legs under the back, stepping as it lurches.
    for (k, lu) in [-10, -5, 0].into_iter().enumerate() {
        let step = if rg.state == 2 { ((t * 5.0 + k as f32 * 2.1).sin() * 1.5) as i32 } else { 0 };
        // (Down into the trench it has dug, not dangling over it; the art critic.)
        for w in -3..3 {
            put(&mut pen, f, lu + step * (1 - w.max(0)) + ju, w + lift + jw, lin(0.1, 0.1, 0.12));
        }
    }

    // The back: four stepped plates, each a block lower than the one in front,
    // trailing (a block of lag each) while it lurches.
    for k in 0..4 {
        let u0 = -14 + k * 4;
        let top0 = 5 + k + tilt * (3 - k) / 3 + if elite && k >= 1 { 2 } else { 0 };
        let lag = if rg.state == 2 { (((t * 3.0) - k as f32 * 0.7).sin() * 0.8).round() as i32 } else { 0 };
        // (Each plate arched, overlapping the one behind it by a block: a
        // carapace, not a row of boxes.)
        for du in -1..4 {
            let u = u0 + du;
            let top = top0 - if du == -1 || du == 3 { 1 } else { 0 };
            for w in 2..=top {
                let wl = w + lag + lift + jw;
                let uu = u + ju;
                let colour = if let Some(c) = temper(u, w) {
                    c
                } else if w == top && elite && k >= 1 {
                    // The Elite's lit lip.
                    grain(STEEL[0], id, u, w)
                } else if w >= top - 1 {
                    // Caked with the ground's dust.
                    let d = 0.32 + 0.08 * sh(id, u, w);
                    lin(d * 1.05, d, d * 0.88)
                } else if elite && refit_plate(id, u, w) {
                    grain(PRIMER[1], id, u, w)
                } else if du == -1 {
                    // The plate's seam: grime, and a rivet every 4 on the Elite.
                    if elite && w % 4 == 0 { grain(BRASS[1], id, u, w) } else { grain(RUST[3], id, u, w) }
                } else {
                    grain(RUST[(1 + (sh(id, u, w) * 2.0) as usize).min(3)], id, u, w)
                };
                put(&mut pen, f, uu, wl, colour);
            }
        }
    }

    // The shield: a dome 12 wide and 9 tall over the claws, a step lighter
    // than the back, its top caked in dust.
    for du in 0..12 {
        let u = 2 + du;
        let x = du as f32 - 5.5;
        let top = (9.0 - x * x / 6.0).round() as i32 + 1;
        for w in 3..=top {
            let colour = if let Some(c) = temper(u, w) {
                c
            } else if w >= top - 1 {
                let d = 0.36 + 0.08 * sh(id, u, w);
                lin(d * 1.05, d, d * 0.88)
            } else if w == 3 {
                grain(PRIMER[3], id, u, w)
            } else {
                grain(PRIMER[(sh(id, u, w) * 1.6) as usize], id, u, w)
            };
            put(&mut pen, f, u + ju, w + lift + jw, colour);
        }
    }
    // The slit lamp under the shield's lip.
    put(&mut pen, f, 10 + ju, 4 + lift + jw, f.light(1.0));
    put(&mut pen, f, 11 + ju, 4 + lift + jw, f.light(1.0));
    if elite {
        // The second lamp group, on the back.
        put(&mut pen, f, -7 + ju, 6 + tilt + lift + jw, f.light(0.9));
        put(&mut pen, f, -6 + ju, 6 + tilt + lift + jw, f.light(0.9));
    }

    // The claws: two toothed shovels, the far one 3 blocks back, a block up and a step darker, each
    // scooping on its own rhythm (0.6-0.9 s, seeded) along an arc about its shoulder: down and
    // forward into the ground, then up and back over the shoulder, in sub-block steps (the art
    // critic, 28 Dec: whole-block jumps read as fits and jerks). No row of slots, no even teeth: a
    // few tips of different lengths (no faces).
    for (k, far) in [(0u32, false), (1, true)] {
        let period = 0.6 + 0.3 * sh(id, k as i32, 3);
        let ph = ((t * rate / period) + sh(id, k as i32, 4) * 3.0).rem_euclid(1.0);
        // The arc's angle: -0.7 (raised back) to +0.9 rad (bitten in), quick down, slower back.
        let th = if working {
            if ph < 0.4 { -0.7 + 1.6 * (ph / 0.4) } else { 0.9 - 1.6 * ((ph - 0.4) / 0.6) }
        } else if flying {
            -1.0
        } else {
            -0.2
        };
        let r = 3.2;
        let pivot = (9.0 - if far { 3.0 } else { 0.0 }, 4.0 + lift as f32 + if far { 1.0 } else { 0.0 });
        let (du, dw) = (r * th.sin(), -r * (1.0 - th.cos()) - if working { 1.6 * th.max(0.0) } else { 0.0 });
        let dark = if far { 0.72 } else { 1.0 };
        let shovel = ["  #####", "#######", "########", " #######", "  #####"];
        for (row, line) in shovel.iter().enumerate() {
            for (c, ch) in line.bytes().enumerate() {
                if ch == b' ' {
                    continue;
                }
                let (u, w) = (c as i32, 4 - row as i32);
                let colour = if elite && c == 0 && row == 1 {
                    // The Elite's BRASS collar at the joint.
                    c3(BRASS[1], dark)
                } else if row == 4 || (row == 3 && c == 7) {
                    // The worn cutting edge.
                    c3(STEEL[0], dark * 0.95)
                } else {
                    c3(STEEL[(1 + (sh(id, u, w + k as i32) * 1.8) as usize).min(2)], dark)
                };
                pen.block((pivot.0 + du + u as f32 - 1.0 + ju as f32) * f.face, pivot.1 + dw + w as f32 - 4.0 + jw as f32, colour);
            }
        }
        // Three tips of different lengths under the edge, straw at their ends.
        for (c, n) in [(2, 1 + (sh(id, 2, k as i32) * 2.0) as i32), (5, 2), (7, 1)] {
            for j in 1..=n {
                let colour = if j == n { c3(TEMPER[0], dark) } else { c3(STEEL[1], dark) };
                pen.block((pivot.0 + du + c as f32 - 1.0 + j as f32 * 0.4 + ju as f32) * f.face, pivot.1 + dw - 4.0 - j as f32 + jw as f32, colour);
            }
        }
    }
    if elite {
        // The seam-follower snout: a probe under the claws, its tip lit.
        for w in -3..1 {
            put(&mut pen, f, 12 + ju, w + lift + jw, if w == -3 { f.light(0.8) } else { grain(STEEL[1], id, 12, w) });
        }
    }

    if oc {
        // The infection: a knot sunk in the second back plate, veins down its seam and along the
        // belly to the claws, and one back along the crown.
        let k = (graft_at.0 + ju, graft_at.1 + lift + jw);
        let belly: &[(i32, i32)] = &[(k.0 - 1, k.1), (k.0 - 1, 3 + lift + jw), (8 + ju, 3 + lift + jw)];
        let crown: &[(i32, i32)] = &[(k.0 - 5, k.1 + 1)];
        draw_infection(&mut pen, f, &g, id, k, &[belly, crown], false);
    }
    drop(pen);

    // Dust off the claws while they bite (near-grey, thin).
    if working && rg.b + rg.c > 0.0 {
        let (cx, cy) = f.world(12.0 * f.face, 1.0);
        let k = ((rg.b + rg.c) / 30.0).clamp(0.2, 1.0);
        let side = if f.face > 0.0 { -1.0 } else { 1.0 };
        crate::smoke::wisp(cx, cy, f.now, 0.8 * k, side, 0.0);
    }
}
