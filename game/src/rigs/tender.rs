//! The tender, "the cleaning station" (docs/art-direction/2026-12-28-unit-
//! set/direction.md; the cleaner wrasse, and real welding): the picture of
//! the sim's repair rate (dft-sim units/rig_tender.rs). A 36 x 14 hull
//! hanging low over a flock, pale STEEL over a black lateral stripe that
//! widens to the tail, a comb of 8-16 belly hatches each holding a 2 x 1
//! bone mite with a lamp. The mites hop out to the working cutters and the
//! flock's cloud and weld with short lasers (1 block wide, 2-4 long, white-
//! yellow, the arc's light, FIRE sparks falling, now and then a scrap block
//! knocked off: never a healing glyph, habit 27); a patient smokes a moment
//! as the weld starts. Belly sacs, dark membranes with the swarm's colour
//! glinting through, deflate as its ration is handed out (lit bright they read
//! as "healing": the cinematic critic, 28 Dec); its dorsal fin, a swept
//! membrane on uneven spines (never an upright comb: the art critic), climbs
//! the TEMPER steps as it drains the flock's heat, venting near-grey; its
//! scrap hopper fills. The hull is plated in uneven plates, weathered, not
//! flat grey.
//!
//! Elite: the crown raised 2 with a lit STEEL lip, refit plates, BRASS
//! collars, a second lamp; the fix shown: a heavy-hull cradle arm on its back
//! at the bow, three plated segments on sinew joints ending in a clamp,
//! reaching for the hauler it tends (a straight 16-block bar was the art
//! critic's finding), and mites at the hauler. Overclocked SURGEON: the
//! infection (a knot sunk in its back, VAT veins along the stripe's edge to
//! the hatch comb, heat streaks); mites carry wreck parts and bolt them onto
//! a cohort (lumps of scrap with a VAT glint riding the cutters); a failing
//! graft bursts in sparks and cutters tumble out of the air.

use super::*;
use crate::parts::{BRASS, OIL, PRIMER, RUST, STEEL, TEMPER, VERDI};

fn put(pen: &mut Pen, f: &Frame, u: i32, w: i32, c: [f32; 4]) {
    pen.block(u as f32 * f.face, w as f32, c);
}

fn hr(id: u32, i: i32, s: i32) -> f32 {
    sh(id ^ 0x7E4D, i, s)
}

/// The hull's top and bottom at column u (u from -18 tail to +17 nose).
fn profile(u: i32, elite: bool) -> (i32, i32) {
    let x = (u as f32 + 1.0) / 18.0;
    let k = (1.0 - x * x).max(0.0);
    let top = (8.0 * k.powf(0.55)).round() as i32 + if elite && (-10..=8).contains(&u) { 2 } else { 0 };
    let bot = -((4.0 * k.powf(0.5)).round() as i32);
    (top.max(0), bot.min(0))
}

/// The belly hatches: 8-16 in an uneven comb (u of each).
fn hatches(id: u32) -> Vec<i32> {
    let mut out = Vec::new();
    let mut u = -13;
    let mut i = 0;
    while u <= 12 && out.len() < 16 {
        out.push(u);
        u += 2 + (hr(id, i, 1) * 2.6) as i32;
        i += 1;
    }
    out
}

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let elite = rg.tier != Tier::Normal;
    let oc = rg.tier == Tier::Overclocked;
    let g = graft_state(rg, f.now);
    let t = f.now;
    let tending = rg.state == 1;
    let (ju, jw) = (g.shudder.0 as i32, g.shudder.1 as i32);
    let (ration, full) = rg.pts.first().copied().unwrap_or((1.0, 1.0));
    let fill = (ration / full.max(1e-9)).clamp(0.0, 1.0) as f32;
    let failed_at = rg.pts.get(1).map_or(-1e9, |p| if p.0 > 0.0 { p.0 } else { -1e9 });
    let fail_p = rg.pts.get(2).copied().unwrap_or((f.x, f.y));
    let cradle = rg.pts.get(3).copied().unwrap_or((f.x, f.y));
    let patients: Vec<(f64, f64)> = rg.pts.iter().skip(4).copied().collect();
    // How much heat it is taking: the trips it cooled this second.
    let heat = if tending { (rg.b / 25.0 + rg.a / 1400.0).clamp(0.0, 1.0) } else { 0.0 };
    let combs = hatches(id);
    let graft_at = (-6, 6 + if elite { 2 } else { 0 });
    // (Gently bobbing as it hangs: two unrelated rates; Elite steadier.)
    let bob = if tending && !elite { (((t * 0.7).sin() + (t * 1.13 + 1.0).sin()) * 0.6).round() as i32 } else { 0 };

    let rr = (f.x * f.x + f.y * f.y).sqrt().max(1.0);
    let up = (f.x / rr, f.y / rr);
    let down = (-up.0, -up.1);

    {
        let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
        // The hull.
        for u in -18..18 {
            let (top, bot) = profile(u, elite);
            for w in bot..=top {
                // The lateral stripe: from the nose's eye to the tail, widening.
                let stripe_c = ((u as f32 + 18.0) / 36.0 * -1.5 + 1.5).round() as i32;
                let half = 1 + ((17 - u) as f32 / 12.0) as i32;
                let in_stripe = (w - stripe_c).abs() < half.min(3) && u < 15;
                let colour = if elite && w == top && (-10..=8).contains(&u) {
                    grain(STEEL[0], id, u, w)
                } else if w == bot {
                    c3(OIL[1], 1.3)
                } else if in_stripe {
                    c3(OIL[0], 1.0 + 0.3 * sh(id, u, w))
                } else if w < stripe_c {
                    // The belly: darker steel with its dust tide.
                    if w == bot + 1 && sh(id, u, 3) < 0.6 { let d = 0.3 + 0.08 * sh(id, u, w); lin(d * 1.05, d, d * 0.88) } else { grain(STEEL[2], id, u, w) }
                } else if plate_seam(id, u, w) && w < top {
                    // The seams between its uneven plates.
                    if elite && w % 4 == 0 { grain(BRASS[1], id, u, w) } else { c3(OIL[0], 1.7) }
                } else if elite && refit_plate(id, u, w) {
                    grain(PRIMER[1], id, u, w)
                } else if sh(id ^ 0x2B, u, w / 2) < 0.07 {
                    // A rust streak.
                    grain(RUST[2], id, u, w)
                } else if w >= top - 1 {
                    // The back's grime: dust caked on top.
                    let d = 0.34 + 0.08 * sh(id, u, w);
                    lin(d * 1.05, d, d * 0.9)
                } else {
                    plate_colour(id, u, w)
                };
                put(&mut pen, f, u + ju, w + bob + jw, colour);
            }
        }
        // The tail fin, forked.
        for k in 0..4 {
            put(&mut pen, f, -19 - k + ju, 2 + k + bob + jw, grain(STEEL[1], id, -19 - k, k));
            put(&mut pen, f, -19 - k + ju, -1 - k / 2 + bob + jw, grain(STEEL[2], id, -19 - k, -k));
        }
        // The eye: the swarm's lamp slit at the bow (Elite: a second group aft).
        put(&mut pen, f, 13 + ju, 2 + bob + jw, f.light(1.0));
        put(&mut pen, f, 14 + ju, 2 + bob + jw, f.light(1.0));
        if elite {
            put(&mut pen, f, -12 + ju, 5 + bob + jw, f.light(0.9));
            put(&mut pen, f, -11 + ju, 5 + bob + jw, f.light(0.9));
        }
        // The dorsal fin on its back, its radiator: a low membrane swept back over uneven spines,
        // tallest behind the middle; TEMPER climbs the spines' tips with the heat taken.
        {
            let mut u = -13;
            let mut k = 0;
            let mut spines = Vec::new();
            while u <= 4 {
                spines.push(u);
                u += 2 + (hr(id, k, 2) * 2.4) as i32;
                k += 1;
            }
            let height = |u: i32| -> i32 {
                let x = (u as f32 + 5.0) / 9.5;
                (3.6 * (1.0 - x * x).max(0.0)).round() as i32
            };
            // The membrane first: dark wet steel, its top edge sloping back.
            for m in -15..=4 {
                let hgt = height(m + 1);
                let (top, _) = profile(m, elite);
                for j in 0..hgt {
                    put(&mut pen, f, m + ju, top + 1 + j + bob + jw, c3(STEEL[2], 0.45 + 0.08 * sh(id, m, j)));
                }
            }
            // The spines over it, each raking back a block a row.
            for (k, &su) in spines.iter().enumerate() {
                let hgt = height(su) + (hr(id, k as i32, 6) * 1.6) as i32;
                let lit = (heat * (hgt as f32 + 0.5)).round() as i32;
                let (top, _) = profile(su, elite);
                for j in 0..hgt.max(1) {
                    let tip = j + lit >= hgt;
                    let colour = if tip && lit > 0 { grain(TEMPER[if j + 1 == hgt && heat > 0.75 { 1 } else { 0 }], id, su, j) } else { c3(OIL[1], 1.4 + 0.2 * sh(id, su, j)) };
                    put(&mut pen, f, su - j + ju, top + 1 + j + bob + jw, colour);
                }
            }
        }
        // The scrap hopper at the stern, filling as the ration goes.
        let spent = ((1.0 - fill) * 4.0).round() as i32;
        for du in 0..4 {
            for dw in 0..4 {
                let (u, w) = (-16 + du, 5 + dw);
                let wall = du == 0 || du == 3 || dw == 0;
                let colour = if wall { grain(STEEL[2], id, u, w) } else if dw <= spent { grain(RUST[(sh(id, u, w) * 3.0) as usize], id, u, w) } else { c3(OIL[1], 1.0) };
                put(&mut pen, f, u + ju, w + bob + jw, colour);
            }
        }
        // The belly sacs between the hatches: the ration, deflating.
        let sacs = [-9, -1, 7];
        for (k, su) in sacs.into_iter().enumerate() {
            let (_, bot) = profile(su, elite);
            let r = 0.8 + 1.8 * fill;
            for du in -3..=3 {
                for dw in 1..=4 {
                    let x = du as f32 / (r * 0.9 + 0.5);
                    let y = dw as f32 / (r + 0.3);
                    let lump = 0.85 + 0.3 * sh(id ^ 0x5AC5, du + k as i32 * 9, dw);
                    if x * x + y * y > lump {
                        continue;
                    }
                    let edge = x * x + y * y > lump * 0.55;
                    // (A dark membrane, the swarm's colour only glinting through it and in one wet
                    // highlight at its front shoulder.)
                    let glint = du == 1 && dw == 1 && fill > 0.2;
                    let colour = if fill < 0.08 {
                        c3(OIL[0], 1.4)
                    } else if glint {
                        f.light(0.6)
                    } else if edge {
                        lin(0.07 + f.lc[0] * 0.04, 0.065 + f.lc[1] * 0.04, 0.075 + f.lc[2] * 0.04)
                    } else {
                        lin(0.06 + f.lc[0] * (0.05 + 0.07 * fill), 0.055 + f.lc[1] * (0.05 + 0.07 * fill), 0.065 + f.lc[2] * (0.05 + 0.07 * fill))
                    };
                    put(&mut pen, f, su + du + ju, bot - dw + bob + jw, colour);
                }
            }
        }
        // The hatch comb: mites at home sit in theirs.
        let n = combs.len() as i32;
        for (i, &hu) in combs.iter().enumerate() {
            let (_, bot) = profile(hu, elite);
            let out = tending && mite_phase(id, i as i32, t).is_some();
            put(&mut pen, f, hu + ju, bot + bob + jw, c3(OIL[1], 0.8));
            put(&mut pen, f, hu + 1 + ju, bot + bob + jw, c3(OIL[1], 0.8));
            if !out {
                let k = 0.6 + 0.1 * sh(id, hu, 1);
                put(&mut pen, f, hu + ju, bot - 1 + bob + jw, lin(k * 1.05, k, k * 0.92));
                put(&mut pen, f, hu + 1 + ju, bot - 1 + bob + jw, f.light(0.7));
            }
            let _ = n;
        }
        // Elite: the cradle arm on its back at the bow, raised for the heavy
        // hull it tends (the flock's hauler, over it).
        if elite {
            // Toward the hauler it cradles, in its own frame (u forward, w up).
            let d = (cradle.0 - f.x, cradle.1 - f.y);
            let side = (-up.1, up.0);
            let (du, dw) = ((d.0 * side.0 + d.1 * side.1) as f32 * f.face, (d.0 * up.0 + d.1 * up.1) as f32);
            cradle_arm(&mut pen, f, id, t, (6 + ju, profile(6, elite).0 + bob + jw), (du, dw));
        }
        if oc {
            // The infection: a knot sunk in its back, two short veins stepping down the plates to
            // hatches either side of it (never along the whole hull: a frame round it read as a
            // box).
            let k = (graft_at.0 + ju, graft_at.1 - 1 + bob + jw);
            let near: Vec<i32> = combs.iter().copied().filter(|&h| (h - graft_at.0).abs() <= 9).collect();
            let ha = near.first().copied().unwrap_or(-10);
            let hf = near.last().copied().unwrap_or(-2);
            // (Jogging down the plates, not straight: one to an aft hatch, one shorter toward the
            // bow; never mirrored.)
            let aft: [(i32, i32); 5] = [(k.0 - 1, k.1 - 2), (k.0 - 3, k.1 - 3), (k.0 - 3, 2 + bob + jw), (ha + 1 + ju, 1 + bob + jw), (ha + 1 + ju, profile(ha, elite).1 + 1 + bob + jw)];
            let fore: [(i32, i32); 4] = [(k.0 + 3, k.1), (k.0 + 5, k.1 - 2), (hf + 2 + ju, 3 + bob + jw), (hf + 4 + ju, 1 + bob + jw)];
            draw_infection(&mut pen, f, &g, id, k, &[&aft, &fore], false);
        }
    }

    // Vented heat: near-grey exhaust off the fins.
    if heat > 0.15 {
        let (cx, cy) = f.world(-6.0 * f.face, 12.0);
        crate::smoke::wisp(cx, cy, t, 0.5 * heat, -f.face as f64, 0.0);
    }

    if !tending {
        return;
    }
    // The mites: out to a patient (a working cutter, the flock's cloud, or
    // on the Elite now and then the cradled hauler), weld, and back.
    let cloud = rg.goal;
    for (i, &hu) in combs.iter().enumerate() {
        let i = i as i32;
        let Some((ph, cyc)) = mite_phase(id, i, t) else { continue };
        let (_, bot) = profile(hu, elite);
        let home = f.world((hu as f32 + 0.5) * f.face, (bot - 1 + bob) as f32);
        // Its patient this trip.
        let pick = hr(id, i, cyc as i32 & 0xFFFF);
        let target = if elite && pick < 0.2 {
            (cradle.0 + up.0 * 3.0, cradle.1 + up.1 * 3.0)
        } else if !patients.is_empty() && (pick < 0.75 || (cloud.0 - f.x).hypot(cloud.1 - f.y) > 50.0) {
            patients[(hr(id, i, 3 + cyc as i32) * patients.len() as f32) as usize % patients.len()]
        } else {
            let s = (hr(id, i, 5 + cyc as i32) as f64 - 0.5) * 24.0;
            let side = (up.1, -up.0);
            (cloud.0 + side.0 * s + up.0 * 3.0, cloud.1 + side.1 * s + up.1 * 3.0)
        };
        // The mite stands off its patient a block or two (to weld at it).
        let off = if hr(id, i, 11) < 0.5 { 2.5 } else { -2.5 };
        let side = (up.1, -up.0);
        let spot = (target.0 + side.0 * off + up.0 * 1.0, target.1 + side.1 * off + up.1 * 1.0);
        let (p, welding) = if ph < 0.25 {
            // A hop: a low arc out.
            let k = ph / 0.25;
            let k = k * k * (3.0 - 2.0 * k);
            let lift = 9.0 * (k * std::f64::consts::PI).sin();
            ((home.0 + (spot.0 - home.0) * k + up.0 * lift, home.1 + (spot.1 - home.1) * k + up.1 * lift), false)
        } else if ph < 0.8 {
            (spot, true)
        } else {
            let k = (ph - 0.8) / 0.2;
            let k = k * k * (3.0 - 2.0 * k);
            let lift = 7.0 * (k * std::f64::consts::PI).sin();
            ((spot.0 + (home.0 - spot.0) * k + up.0 * lift, spot.1 + (home.1 - spot.1) * k + up.1 * lift), false)
        };
        let face = if off > 0.0 { -1.0 } else { 1.0 };
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(p.0, p.1), f.half, f.angle);
        let k = 0.62 + 0.1 * hr(id, i, 9);
        let bone = lin(k * 1.05, k, k * 0.9);
        // A bone mite: a 3 x 2 shell, its lamp at the front, two legs folded under (splayed
        // as it welds).
        pen.block(-face, 0.0, c3([k * 0.8, k * 0.76, k * 0.7], 1.0));
        pen.block(0.0, 0.0, bone);
        pen.block(face, 0.0, f.light(0.8));
        pen.block(-face, 1.0, bone);
        pen.block(0.0, 1.0, lin(k * 1.1, k * 1.05, k * 0.95));
        let splay = if welding { 1.0 } else { 0.0 };
        pen.block(-face * (1.0 + splay), -1.0, c3(OIL[1], 1.5));
        pen.block(face * splay, -1.0, c3(OIL[1], 1.5));
        // SURGEON: some carry a wreck part out to bolt on.
        let surgeon = oc && rg.d > 0.0 && hr(id, i, 13 + cyc as i32) < 0.5;
        if surgeon && ph < 0.4 {
            pen.block(0.0, -1.0, grain(RUST[2], id, i, 1));
            pen.block(face, -1.0, c3(OIL[0], 1.3));
        }
        if welding {
            // The laser: 1 block wide, 2-4 long, toward the patient; it
            // flickers (on in bursts, two unrelated rates).
            let len = 2 + (hr(id, i, 17 + cyc as i32) * 2.99) as i32;
            let on = ((t * 9.0 + hr(id, i, 19) as f64 * 5.0).sin() + (t * 13.7).sin() * 0.6) > -0.3;
            if on {
                for j in 1..=len {
                    let c = if j == len { look_fire(0) } else { look_fire(1) };
                    pen.block(face * (1.0 + j as f32), 0.0, c);
                }
                drop(pen);
                let reach = face as f64 * (1.0 + len as f64);
                let tip = (p.0 + side.0 * reach, p.1 + side.1 * reach);
                crate::fx::emit(tip.0, tip.1, 4.0, [255.0, 240.0, 190.0], 0.7);
                // Sparks now and then, falling.
                if ((t * 11.0 + hr(id, i, 21) as f64 * 7.0).fract()) < 0.12 {
                    crate::fx::spark(tip.0, tip.1, 2, [255.0, 200.0, 90.0], 6.0);
                }
            } else {
                drop(pen);
            }
            // The patient smoking a moment as the weld starts (in worn, out mended).
            if (0.25..0.4).contains(&ph) {
                crate::smoke::wisp(target.0, target.1, t, 0.6, if off > 0.0 { 0.5 } else { -0.5 }, 0.0);
            }
            // A scrap block knocked off mid-weld, falling.
            let kt = (ph - 0.55) * cycle_s(id, i);
            if (0.0..1.2).contains(&kt) && hr(id, i, 23 + cyc as i32) < 0.5 {
                let fall = 0.5 * 9.8 * kt * kt;
                let q = (target.0 + down.0 * fall, target.1 + down.1 * fall);
                let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(q.0, q.1), f.half, f.angle);
                pen.block(0.0, 0.0, grain(RUST[3], id, i, 2));
            }
            // SURGEON: the graft bolted on rides with the cutter.
            if surgeon {
                let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(target.0, target.1 + 0.0), f.half, f.angle);
                pen.block(0.0, 1.0, grain(RUST[1], id, i, 4));
                pen.block(1.0, 1.0, c3(OIL[0], 1.3));
                pen.block(0.0, 2.0, c3(VAT[1], 0.6 + 0.4 * g.light));
            }
        }
    }
    // SURGEON: a graft failing: a shower of sparks and cutters falling.
    if oc {
        let since = t - failed_at;
        if (0.0..1.8).contains(&since) {
            if since < 0.25 {
                crate::fx::spark(fail_p.0, fail_p.1, 5, [255.0, 190.0, 80.0], 22.0);
                crate::fx::emit(fail_p.0, fail_p.1, 10.0, [255.0, 220.0, 150.0], 1.2);
            }
            for i in 0..3 {
                let fall = 0.5 * 9.8 * since * since;
                let sx = (hr(id, i, 31) as f64 - 0.5) * 8.0 + (hr(id, i, 32) as f64 - 0.5) * 6.0 * since;
                let side = (up.1, -up.0);
                let q = (fail_p.0 + down.0 * fall + side.0 * sx, fail_p.1 + down.1 * fall + side.1 * sx);
                let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(q.0, q.1), f.half, f.angle);
                let spin = ((since * 7.0 + i as f64) as i32).rem_euclid(2);
                for k in 0..3 {
                    let (u, w) = if spin == 0 { (k - 1, 0) } else { (0, k - 1) };
                    pen.block(u as f32, w as f32, if k == 1 { c3(TEMPER[1], 1.0) } else { grain(STEEL[2], id, i, k) });
                }
                if since < 0.9 {
                    pen.block(0.0, 1.0, look_fire(2));
                }
            }
        }
    }
}

/// The weld's colours: the fluids' FIRE palette itself (eships.rs), its three hottest steps.
fn look_fire(k: usize) -> [f32; 4] {
    c3(crate::eships::FIRE[k.min(2)], 1.0)
}

/// A mite's trip, seconds: 2.2-3.6, its own.
fn cycle_s(id: u32, i: i32) -> f64 {
    2.2 + 1.4 * hr(id, i, 40) as f64
}

/// Where mite i is in its trip now (0-1) and which trip it is, or None while
/// it rests in its hatch (a share of its trips; each rests its own time).
fn mite_phase(id: u32, i: i32, t: f64) -> Option<(f64, u64)> {
    let c = cycle_s(id, i);
    let rest = 0.4 + 0.9 * hr(id, i, 41) as f64;
    let whole = c + rest;
    let x = t + hr(id, i, 42) as f64 * whole;
    let cyc = (x / whole).floor();
    let into = x - cyc * whole;
    if into >= c {
        return None;
    }
    Some((into / c, cyc as u64))
}

/// Whether hull block (u, w) is a seam between plates: rows of plates 2-4 blocks tall, each row
/// cut into plates 4-9 long, all seeded (never an even grid).
fn plate_seam(id: u32, u: i32, w: i32) -> bool {
    let (row, top) = plate_row(id, w);
    if w == top {
        return true;
    }
    let mut x = -20 + (hr(id, row, 50) * 5.0) as i32;
    let mut k = 0;
    while x < 20 {
        if u == x {
            return true;
        }
        x += 4 + (hr(id, row * 31 + k, 51) * 5.99) as i32;
        k += 1;
    }
    false
}

/// The plate row block row `w` is in, and that row's top (seam) row.
fn plate_row(id: u32, w: i32) -> (i32, i32) {
    let mut y = -6;
    let mut row = 0;
    loop {
        let h = 2 + (hr(id, row, 52) * 2.99) as i32;
        if w < y + h || row > 12 {
            return (row, y + h - 1);
        }
        y += h;
        row += 1;
    }
}

/// A plate's colour: its own tone of steel (some weathered to rust or old primer), a grain, its
/// top row catching the light.
fn plate_colour(id: u32, u: i32, w: i32) -> [f32; 4] {
    let (row, top) = plate_row(id, w);
    // (Which plate along the row: the seams' count left of u.)
    let mut x = -20 + (hr(id, row, 50) * 5.0) as i32;
    let mut k = 0;
    while x < u && x < 20 {
        x += 4 + (hr(id, row * 31 + k, 51) * 5.99) as i32;
        k += 1;
    }
    let pick = hr(id ^ 0x91A7, row * 17 + k, 53);
    let base = if pick < 0.07 { RUST[2] } else if pick < 0.11 { PRIMER[2] } else if pick < 0.5 { STEEL[1] } else { STEEL[2] };
    let lift = if w + 1 == top { 1.12 } else { 1.0 };
    c3(base, lift * (0.9 + 0.16 * sh(id, u, w)))
}

/// The Elite's cradle arm: from its shoulder (body coords) three plated segments on sinew joints,
/// reaching toward `aim` (body coords from the hull's middle) as far as they go, swaying a little,
/// ending in a two-fingered clamp.
fn cradle_arm(pen: &mut Pen, f: &Frame, id: u32, t: f64, shoulder: (i32, i32), aim: (f32, f32)) {
    let lens = [6.0f32, 5.0, 4.0];
    let reach: f32 = lens.iter().sum();
    let sway = (t * 0.6).sin() as f32 * 0.15;
    // (Up and forward when the hauler is far or above; down toward it when near and below.)
    let mut d = (aim.0 - shoulder.0 as f32, aim.1 - shoulder.1 as f32);
    let l = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-3);
    if l > reach * 0.9 {
        d = (d.0 / l * reach * 0.9, d.1 / l * reach * 0.9);
    }
    // Two bends: the shoulder raised, the elbow and wrist folding toward the aim.
    let base = d.1.atan2(d.0);
    let angs = [base + 0.9 + sway, base - 0.5 + sway * 0.5, base - 0.9];
    let mut at = (shoulder.0 as f32, shoulder.1 as f32);
    let mut joints = vec![at];
    for (k, &a) in angs.iter().enumerate() {
        at = (at.0 + lens[k] * a.cos(), at.1 + lens[k] * a.sin());
        joints.push(at);
    }
    let q = |p: (f32, f32)| ((p.0 * f.face).round() as i32, p.1.round() as i32);
    for k in 0..3 {
        let (a, b) = (q(joints[k]), q(joints[k + 1]));
        let thick = 3 - k as i32;
        for o in 0..thick {
            pen.line((a.0, a.1 - o), (b.0, b.1 - o), |i, u, w| {
                if o == 0 {
                    // Overlapping plates along its top, a dark gap at each overlap.
                    if i % 3 == 2 { c3(OIL[0], 1.5) } else { grain(STEEL[0 + (k > 0) as usize], id, u, w) }
                } else if o + 1 == thick && k == 0 {
                    c3(OIL[1], 1.3)
                } else {
                    grain(STEEL[2], id, u, w)
                }
            });
        }
        // The joint: a sinew knuckle, a brass collar.
        pen.block(a.0 as f32, a.1 as f32, c3(VERDI[2], 0.9));
        pen.block(a.0 as f32, (a.1 - 1) as f32, grain(BRASS[1], id, a.0, a.1));
    }
    // The clamp: two fingers either side of the wrist's line.
    let end = joints[3];
    let a = angs[2];
    for s in [-1.0f32, 1.0] {
        let n = (-a.sin() * s, a.cos() * s);
        for j in 1..=3 {
            let p = (end.0 + n.0 * 1.5 + a.cos() * j as f32 * 0.8 - n.0 * (j as f32 - 1.0) * 0.4, end.1 + n.1 * 1.5 + a.sin() * j as f32 * 0.8 - n.1 * (j as f32 - 1.0) * 0.4);
            let c = q(p);
            pen.block(c.0 as f32, c.1 as f32, if j == 3 { grain(BRASS[0], id, c.0, c.1) } else { grain(STEEL[1], id, c.0, c.1) });
        }
    }
}
