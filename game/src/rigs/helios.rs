//! The helios flock, "mirror kites" (docs/art-direction/2026-12-28-unit-set/
//! direction.md, and the director's answer 3 to the cinematic critic, 28 Dec:
//! alignment and flash, not outline). Every kite is a sail `helios_kite_m`
//! across (the sim's honest size: what it catches is what falls on it), seen
//! edge on as a stepped slash two blocks thick: its face polished STEEL[2]
//! tinted with the sky, its back a dark membrane with bone veins at uneven
//! spacing and OIL_SHEEN roots at its ends (never blue: habit 29). Every kite
//! is turned the same way, its face to the star, so at play zoom the flock
//! is a field of parallel slashes against the swarm's random specks. The
//! flock is a ragged lens 3-5 times wider than tall, its long side square to
//! the star, in the clear sky over the mother swarm's top edge; it bends and
//! drifts as a whole. At seeded gaps of 3-10 s it re-trims: a flash of STEEL 0
//! rolls along it end to end in about a second, each kite lit 0.2-0.4 s
//! (`spectacle_helios_glint` widens it and throws a glint). Full kites fold
//! and dive in turn to the energy ships (eships.rs) to discharge (carried,
//! never beamed); in the body's shadow they fold and roost on the ships'
//! backs.
//!
//! Elite: a lit STEEL lip on each sail's leading end, refit plates on some
//! backs, and the fix: a glowing cell under each kite, banking the day's catch
//! for the night. Overclocked (BURNING GLASS): a queen sail carries the
//! infection (veins along its spine to its ends, a small knot: rigs.rs
//! `draw_infection`); the flock comes down over the busiest flock and tilts
//! into one ragged mirror, each sail halfway between the star and the focus
//! (a heliostat), its beam a contiguous 2-block body of FIRE[2]-[3] stopping
//! at the first solid cell (the sim's `mark`), FIRE[0] only in the 2 x 2 spot
//! where it lands; the ground under it melts, glasses and scorches (the sim's
//! looks); on a stall the mirror breaks apart.

use super::*;
use crate::parts::{OIL, OIL_SHEEN, PRIMER, STEEL};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// Each flock's dish: how far formed (0-1), and when last drawn (real s).
static DISH: LazyLock<Mutex<HashMap<u32, (f64, f32)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// Where each flock's focus is drawn (world m), easing to the sim's `mark` (it moves once a game
/// second): the beam sweeps, never jumps.
static FOCUS: LazyLock<Mutex<HashMap<u32, (f64, f64, f64)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// A world point in its own frame (u along the ground, w up; m; not mirrored).
fn local(f: &Frame, p: (f64, f64)) -> (f32, f32) {
    let (dx, dy) = (p.0 - f.x, p.1 - f.y);
    let (s, c) = (f.angle as f64).sin_cos();
    ((dx * c + dy * s) as f32, (-dx * s + dy * c) as f32)
}

/// A world direction in its own frame.
fn local_dir(f: &Frame, d: (f64, f64)) -> (f32, f32) {
    let (s, c) = (f.angle as f64).sin_cos();
    ((d.0 * c + d.1 * s) as f32, (-d.0 * s + d.1 * c) as f32)
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

fn norm(v: (f32, f32)) -> (f32, f32) {
    let l = (v.0 * v.0 + v.1 * v.1).sqrt().max(1e-6);
    (v.0 / l, v.1 / l)
}

const BONE: [f32; 3] = [0.44, 0.42, 0.37];
const MEMBRANE: [f32; 3] = [0.10, 0.085, 0.10];

/// The flash waves: the start of the one now (game s) and its direction, from seeded gaps of 3-10 s.
fn wave_now(id: u32, now: f32) -> (f32, f32) {
    let mut t = 1.0f32;
    let mut k = 0;
    let mut last = -100.0f32;
    while k < 4000 {
        let gap = 3.0 + 7.0 * sh(id, k, 61);
        if t > now {
            break;
        }
        last = t;
        t += gap;
        k += 1;
    }
    (last, if sh(id, k, 62) < 0.5 { 1.0 } else { -1.0 })
}

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let elite = rg.tier != Tier::Normal;
    let oc = rg.tier == Tier::Overclocked;
    let g = graft_state(rg, f.now);
    let t = f.now as f32;
    let flying_in = rg.state == dft_sim::swarm::RIG_DESCEND || rg.state == dft_sim::swarm::RIG_LEAVE;
    let roosting = rg.state == 2;
    let n = rg.pts.len().max(if flying_in { 40 } else { 0 });
    // (The sail's span as the sim sizes it, `helios_kite_m`: it rides in `dir`.)
    let span = if rg.dir.abs() > 2.0 { rg.dir.abs() } else { 32.0 }.clamp(4.0, 120.0);
    let glint = crate::tune::spectacle(dft_sim::spectacle::Part::HeliosGlint) as f32;
    // The dish: formed while the sim holds the mirror (not in a stall), eased over 2 s.
    let dish = {
        let want = if rg.state == 3 && rg.d >= 0.5 && rg.mood != 2 { 1.0 } else { 0.0 };
        let mut m = DISH.lock().unwrap();
        let e = m.entry(id).or_insert((f.real_t, 0.0));
        let dt = (f.real_t - e.0).clamp(0.0, 0.2) as f32;
        // (A stall breaks it at once; it forms slowly.)
        let rate = if want < e.1 { 4.0 } else { 0.6 };
        e.1 += (want - e.1) * (dt * rate).min(1.0);
        e.0 = f.real_t;
        e.1
    };
    // The star's direction in its frame (the sim's `goal`), the faces turned to it (never to the
    // ground: at night the Elite's lie flat).
    let sun = local_dir(f, rg.goal);
    let sunlit = rg.a > 0.02 && sun.1 > 0.0;
    let face_n = if sunlit { norm((sun.0, sun.1.max(0.15))) } else { (0.0, 1.0) };
    // The lens: its long side square to the star (tilted at most 35 degrees), 4 times wider
    // than tall, breathing slowly (two unrelated rates), bending as a whole.
    let along = {
        let a = (-face_n.1).atan2(face_n.0) + std::f32::consts::FRAC_PI_2;
        let a = (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let a = if a.abs() > std::f32::consts::FRAC_PI_2 { a - std::f32::consts::PI * a.signum() } else { a };
        let a = a.clamp(-0.61, 0.61);
        (a.cos(), a.sin())
    };
    let across = (-along.1, along.0);
    let lw = span * (n.max(4) as f32).sqrt() * (0.95 + 0.08 * ((t * 0.11).sin() * 0.6 + (t * 0.047 + 1.3).sin() * 0.4));
    let lh = lw / (4.0 + 0.6 * (t * 0.083 + 0.7).sin());
    let bend = lh * 0.6 * ((t * 0.05).sin() * 0.7 + (t * 0.13 + 2.0).sin() * 0.3);
    // The flash wave now: where its front is along the lens (-1..1), if rolling.
    let (w0, wdir) = wave_now(id, t);
    let wave_s = t - w0;
    // The focus as drawn: eased toward the sim's over about a second of game time.
    let mark = {
        let mut m = FOCUS.lock().unwrap();
        let e = m.entry(id).or_insert((rg.mark.0, rg.mark.1, f.now));
        let dt = (f.now - e.2).clamp(0.0, 0.5);
        let k = (dt * 3.0).min(1.0);
        if (rg.mark.0 - e.0).hypot(rg.mark.1 - e.1) > 400.0 {
            (e.0, e.1) = rg.mark;
        }
        e.0 += (rg.mark.0 - e.0) * k;
        e.1 += (rg.mark.1 - e.1) * k;
        e.2 = f.now;
        (e.0, e.1)
    };
    // The dish's geometry (Overclocked): facing the focus, ragged rows.
    let (fu, fw) = local(f, mark);
    let fl = (fu * fu + fw * fw).sqrt().max(1.0);
    let to_focus = (fu / fl, fw / fl);
    let dish_t = (-to_focus.1, to_focus.0);
    let per_row = ((n as f32 * 1.6).sqrt().ceil() as usize).max(1);
    // Where kite i is in the lens (own frame) and where along it (-1..1).
    let flock_at = |i: usize| -> ((f32, f32), f32) {
        let bx = sh(id, i as i32, 1) * 2.0 - 1.0;
        let by = (sh(id, i as i32, 2) * 2.0 - 1.0) * (1.0 - bx * bx).max(0.0).sqrt();
        let s = rg.seed;
        let dx = (dft_sim::noise::fbm(s, bx as f64 * 0.9 + f.now * 0.05, by as f64 * 0.9, 2) as f32 - 0.5) * 0.5;
        let dy = (dft_sim::noise::fbm(s ^ 0x33, bx as f64 * 0.9, by as f64 * 0.9 + f.now * 0.04, 2) as f32 - 0.5) * 0.9;
        // (Its ragged edge: the lens's height wanders along it.)
        let rag = 0.75 + 0.5 * dft_sim::noise::fbm(s ^ 0x99, bx as f64 * 1.7, 0.3, 2) as f32;
        let (x, y) = (bx + dx, (by + dy) * rag);
        let x_m = x * lw * 0.5;
        let y_m = y * lh * 0.5 - bend * x * x;
        let p = (along.0 * x_m + across.0 * y_m, along.1 * x_m + across.1 * y_m);
        if dish <= 0.0 {
            return (p, x);
        }
        let row = (i / per_row) as f32;
        let j = (i % per_row) as f32 - (per_row as f32 - 1.0) * 0.5;
        let xd = j * span * 0.8 + (sh(id, i as i32, 3) - 0.5) * span * 0.3;
        // (A shallow dish: its rows bowed toward the focus, ragged.)
        let back = xd * xd / (span * 30.0) - row * 5.0 + (sh(id, i as i32, 4) - 0.5) * 3.0;
        let d = (dish_t.0 * xd - to_focus.0 * back, dish_t.1 * xd - to_focus.1 * back);
        ((p.0 + (d.0 - p.0) * dish, p.1 + (d.1 - p.1) * dish), x)
    };

    let ships = crate::eships::ships_now();
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
    let mut lights = 0;
    let queen_i = if oc && !flying_in { Some(0usize) } else { None };
    for i in 0..n {
        let (charge, t0) = rg.pts.get(i).copied().unwrap_or((0.0, -1.0));
        let ((mut au, mut aw), x) = flock_at(i);
        // Its tilt: every kite the same, to the star; in the dish halfway between the star and
        // the focus (a heliostat).
        let mut nrm = face_n;
        if dish > 0.0 {
            let to = norm((fu - au, fw - aw));
            let h = norm((face_n.0 + to.0, face_n.1 + to.1));
            nrm = norm((nrm.0 + (h.0 - nrm.0) * dish, nrm.1 + (h.1 - nrm.1) * dish));
        }
        // The flash: as the wave passes it, it re-trims (a small turn) and its face flashes.
        let at_wave = (wave_s - (x * wdir + 1.0) * 0.5 * 1.0).max(-1.0);
        let lit_for = 0.2 + 0.2 * sh(id, i as i32, 8);
        let flash = sunlit && dish < 0.5 && (0.0..lit_for).contains(&at_wave);
        if (0.0..lit_for + 0.3).contains(&at_wave) && sunlit {
            let k = 0.2 * (1.0 - (at_wave / (lit_for + 0.3))).max(0.0);
            nrm = norm((nrm.0 - nrm.1 * k, nrm.1 + nrm.0 * k));
        }
        let mut folded = false;
        if flying_in {
            // Down from (or up into) the mother swarm in a loose column behind its lead, folded.
            let k = i as f32 / n as f32;
            au = (sh(id, i as i32, 9) - 0.5) * 12.0;
            aw = k * 70.0 + (sh(id, i as i32, 10) - 0.5) * 8.0;
            folded = true;
        } else if roosting && !elite {
            // Folding up for the night on a ship's back (else into the mother swarm).
            let k = ease(((f.now - rg.since) / 6.0) as f32);
            let near: Vec<&crate::eships::ShipNow> = ships.iter().filter(|s| s.ready && (s.mid.0 - f.x).hypot(s.mid.1 - f.y) < 420.0).collect();
            let spot = match near.get(i % near.len().max(1)) {
                Some(s) => {
                    let al = (-s.up.1, s.up.0);
                    let xx = (sh(id, i as i32, 11) - 0.5) * s.len as f32 * 0.6;
                    (s.mid.0 + al.0 * xx as f64 + s.up.0 * (s.len * 0.12 + 2.0), s.mid.1 + al.1 * xx as f64 + s.up.1 * (s.len * 0.12 + 2.0))
                }
                None => {
                    let (sn, cs) = (f.angle as f64).sin_cos();
                    let xx = (sh(id, i as i32, 12) as f64 - 0.5) * 80.0;
                    (rg.mother.0 + cs * xx, rg.mother.1 + sn * xx)
                }
            };
            let s = local(f, spot);
            au += (s.0 - au) * k;
            aw += (s.1 - aw) * k;
            folded = k > 0.4;
        } else if t0 >= 0.0 {
            // Its dive to a ship, the dock, the discharge, and back: folded on the way.
            let s = (f.now - t0) as f32;
            let me = f.world(au, aw);
            let into_swarm = {
                let (s, c) = (f.angle as f64).sin_cos();
                (rg.mother.0 + c * au as f64, rg.mother.1 + s * au as f64)
            };
            let dock = crate::eships::ship_near(me).map(|(_, d, _)| d).filter(|d| (d.0 - me.0).hypot(d.1 - me.1) < 400.0).unwrap_or(into_swarm);
            let d = local(f, dock);
            let (k, docked) = if s < 4.0 {
                (ease(s / 4.0), false)
            } else if s < 5.0 {
                (1.0, true)
            } else {
                (1.0 - ease((s - 5.0) / 4.0), false)
            };
            let dip = -18.0 * (k * std::f32::consts::PI).sin() * if s < 4.0 { 1.0 } else { -0.5 };
            au += (d.0 - au) * k;
            aw += (d.1 - aw) * k + dip * (1.0 - k);
            folded = k > 0.15;
            if docked && (charge > 0.0 || s < 4.6) {
                // The discharge: a spark of the swarm's colour at the valve.
                crate::fx::emit(dock.0, dock.1, 6.0, [f.lc[0] * 255.0, f.lc[1] * 255.0, f.lc[2] * 255.0], 0.8);
            }
        }
        let queen = queen_i == Some(i);
        let len = if queen { span * 1.4 } else { span * (0.85 + 0.3 * sh(id, i as i32, 13)) };
        if folded {
            // A furled sail: a short bundle of membrane round its bone spar.
            let tg = (-nrm.1, nrm.0);
            for s in -3..=3i32 {
                let (u, w) = (au + tg.0 * s as f32, aw + tg.1 * s as f32);
                pen.block(u.round(), w.round(), if s == 0 || s.abs() == 3 { c3(BONE, 0.9) } else { grain(MEMBRANE, id, i as i32, s) });
                pen.block((u - nrm.0).round(), (w - nrm.1).round(), grain(MEMBRANE, id ^ 7, i as i32, s));
            }
            if elite {
                pen.block((au - nrm.0 * 2.0).round(), (aw - nrm.1 * 2.0).round(), f.light(0.5 + 0.5 * (charge as f32).min(1.0)));
            }
            continue;
        }
        sail(&mut pen, f, id ^ (i as u32).wrapping_mul(0x9E37), (au, aw), nrm, len, flash, elite, charge as f32, glint, queen);
        if flash && lights < 5 && sh(id, i as i32, 14) < 0.5 {
            let (wx, wy) = f.world(au, aw);
            crate::fx::emit(wx, wy, 8.0 * glint as f64, [235.0, 232.0, 220.0], 0.45);
            lights += 1;
            if glint > 1.2 {
                // (The movie end: a glint thrown on the ground under it.)
                let (gx, gy) = f.world(au - face_n.0 * 160.0, aw - face_n.1 * 160.0);
                crate::fx::emit(gx, gy, 10.0 * glint as f64, [255.0, 250.0, 230.0], 0.3 * (glint - 1.0));
            }
        }
        if queen {
            // The infection: a small knot sunk at the sail's middle, veins along its spine to both
            // ends (the mirror's working edges). (In body coords, mirrored by `face`.)
            let tg = (-nrm.1, nrm.0);
            let k = ((au - nrm.0 * 0.6).round() as i32, (aw - nrm.1 * 0.6).round() as i32);
            let end = |s: f32| (((au + tg.0 * s - nrm.0 * 0.5).round() * f.face) as i32, (aw + tg.1 * s - nrm.1 * 0.5).round() as i32);
            let a1 = [end(len * 0.48)];
            let a2 = [end(-len * 0.48)];
            draw_infection(&mut pen, f, &g, id, ((k.0 as f32 * f.face) as i32, k.1), &[&a1, &a2], true);
        }
    }
    drop(pen);

    // BURNING GLASS: the beam, a contiguous 2-block run from the dish to where it meets the ground.
    if dish > 0.6 {
        let steps = (fl * 2.0).ceil() as i32;
        let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
        let side = (-to_focus.1, to_focus.0);
        for st in 0..=steps {
            let s = st as f32 / steps as f32;
            let (x, y) = (fu * s, fw * s);
            for o in [-0.5f32, 0.5] {
                let (u, w) = ((x + side.0 * o).round(), (y + side.1 * o).round());
                pen.block(u, w, if o < 0.0 { c3(crate::eships::FIRE[2], 1.0) } else { c3(crate::eships::FIRE[3], 1.0) });
            }
        }
        // The spot: 2 x 2 of the hottest step where it lands.
        let (su, sw) = (fu.round(), fw.round());
        for (du, dw) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
            pen.block(su + du - 0.5, sw + dw - 0.5, c3(crate::eships::FIRE[0], 1.0));
        }
        drop(pen);
        crate::fx::emit(mark.0, mark.1, 14.0, [255.0, 220.0, 150.0], 1.2);
        // Scorching the ground: sparks and a thin smoke where it falls.
        crate::fx::spark(mark.0, mark.1, 2, [255.0, 200.0, 120.0], 14.0);
        crate::smoke::wisp(mark.0, mark.1, f.now, 1.0, 0.0, 0.0);
    }
    let _ = (OIL, v);
}

/// One sail seen edge on, its middle at `c` (own frame), its face toward `nrm`: a stepped slash
/// `len` long and two blocks thick, bellied a little away from the star; face STEEL[2] with the
/// sky in it (STEEL 0 in a flash), back membrane with bone veins at uneven spacing, OIL_SHEEN
/// roots at its ends; the Elite's lit lip at its leading end, refit plates on some backs, and the
/// cell under its middle.
#[allow(clippy::too_many_arguments)]
fn sail(pen: &mut Pen, f: &Frame, id: u32, c: (f32, f32), nrm: (f32, f32), len: f32, flash: bool, elite: bool, charge: f32, glint: f32, queen: bool) {
    let tg = (-nrm.1, nrm.0);
    let half = len * 0.5;
    let steps = (len * 2.0).ceil() as i32;
    let thick = if queen { 2.0 } else { 1.0 };
    let refit = elite && sh(id ^ 0xE11E, 0, 0) < 0.4;
    for st in 0..=steps {
        let s = -half + len * st as f32 / steps as f32;
        let x = s / half;
        let belly = -1.2 * (1.0 - x * x);
        let (bu, bw) = (c.0 + tg.0 * s + nrm.0 * belly, c.1 + tg.1 * s + nrm.1 * belly);
        let k = st / 2;
        let root = x.abs() > 0.9;
        // The face.
        let face = if flash {
            c3(STEEL[0], 1.0)
        } else if root {
            c3(OIL_SHEEN, 0.95)
        } else {
            // (Polished steel showing the sky: its darkest step, cool.)
            let q = 0.95 + 0.1 * sh(id, k, 1);
            lin(STEEL[2][0] * 0.9 * q, STEEL[2][1] * 0.97 * q, STEEL[2][2] * 1.08 * q)
        };
        pen.block((bu + nrm.0 * 0.5).round(), (bw + nrm.1 * 0.5).round(), face);
        // The back: membrane, a bone vein every 3-7 blocks.
        let vein = sh(id, k / 2, 2) < 0.28 && k % 2 == 0;
        let mut o = 0.5;
        while o <= thick - 0.5 + 0.01 {
            let back = if flash && glint > 1.5 {
                c3(STEEL[1], 1.0)
            } else if root {
                c3(OIL_SHEEN, 0.8)
            } else if vein {
                c3(BONE, 0.9 + 0.1 * sh(id, k, 3))
            } else if refit && (k / 4) % 3 == 1 {
                grain(PRIMER[2], id, k, 0)
            } else {
                grain(MEMBRANE, id, k, 0)
            };
            pen.block((bu - nrm.0 * o).round(), (bw - nrm.1 * o).round(), back);
            o += 1.0;
        }
    }
    if elite {
        // The lit lip on its leading end (the end nearer the star's side), and the cell under it.
        let (lu, lw) = (c.0 + tg.0 * half, c.1 + tg.1 * half);
        for d in 0..2 {
            pen.block((lu + nrm.0 * (0.5 + d as f32)).round(), (lw + nrm.1 * (0.5 + d as f32)).round(), c3(STEEL[0], 1.0));
        }
        for s in -1..=1 {
            pen.block((c.0 + tg.0 * s as f32 - nrm.0 * 2.0).round(), (c.1 + tg.1 * s as f32 - nrm.1 * 2.0).round(), f.light(0.45 + 0.5 * (charge / 3.0).clamp(0.0, 1.0)));
        }
    }
}
