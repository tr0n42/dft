//! The helios flock, "mirror kites" (docs/art-direction/2026-12-28-unit-set/
//! direction.md): a murmuration of stepped 5 x 3 lozenges, each a polished
//! STEEL face that shows the sky above it and the ground below, a dark
//! membrane back with a bone vein and OIL_SHEEN roots (never blue panels:
//! habit 29). Faces flash STEEL 0 in a ripple across the flock as they catch
//! the star. Full kites dive in turn to dock on the energy storage ships
//! (eships.rs) and discharge (carried, never beamed); in the body's shadow
//! they fold and roost on the ships' backs.
//!
//! Elite: a raised leading edge with a lit STEEL lip, refit plates on some
//! backs, and the fix: a glowing cell under each kite, so it works on in
//! shadow. Overclocked (BURNING GLASS): a queen kite carries the graft, TEMPER
//! on the kites round her; the flock goes over the Accumulator, tilts into one
//! ragged dish and focuses a block beam on its furnace, the focus wandering
//! onto the ground (glassed, by the sim) and the cutters there; on a stall
//! the dish breaks apart.

use super::*;
use crate::parts::{OIL, OIL_SHEEN, PRIMER, STEEL, TEMPER};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// Each flock's dish: how far formed (0-1), and when last drawn (real s).
static DISH: LazyLock<Mutex<HashMap<u32, (f64, f32)>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// A world point in its own frame (u along the ground, w up; m; not mirrored).
fn local(f: &Frame, p: (f64, f64)) -> (f32, f32) {
    let (dx, dy) = (p.0 - f.x, p.1 - f.y);
    let (s, c) = (f.angle as f64).sin_cos();
    ((dx * c + dy * s) as f32, (-dx * s + dy * c) as f32)
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// How a kite shows this frame.
#[derive(Clone, Copy, PartialEq)]
enum Show {
    Face { flash: bool },
    Back,
    Edge,
    Folded,
}

const BONE: [f32; 3] = [0.44, 0.42, 0.37];
const MEMBRANE: [f32; 3] = [0.10, 0.085, 0.10];

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let elite = rg.tier != Tier::Normal;
    let oc = rg.tier == Tier::Overclocked;
    let g = graft_state(rg, f.now);
    let t = f.now as f32;
    let flying_in = rg.state == dft_sim::swarm::RIG_DESCEND || rg.state == dft_sim::swarm::RIG_LEAVE;
    let roosting = rg.state == 2;
    let n = rg.pts.len().max(if flying_in { 40 } else { 0 });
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
    // The murmuration's size, breathing slowly (two unrelated rates).
    let ru = 40.0 + 10.0 * ((t * 0.11).sin() * 0.6 + (t * 0.047 + 1.3).sin() * 0.4);
    let rw = 14.0 + 5.0 * ((t * 0.083 + 0.7).sin() * 0.6 + (t * 0.21).sin() * 0.4);
    // The flash ripple: a front sweeping the flock every few seconds, its timing seeded per sweep.
    let sweep_len = 4.2f32;
    let sweep = (t / sweep_len).floor();
    let sweep_ph = t / sweep_len - sweep;
    let sweep_dir = if sh(id, sweep as i32, 61) < 0.5 { 1.0 } else { -1.0 };
    let front = sweep_dir * (sweep_ph * 1.6 - 0.3 - 0.5) * 2.0 * ru;
    let sunlit = rg.a > 0.02;
    // The dish's geometry: facing the focus, three ragged rows.
    let (fu, fw) = local(f, rg.mark);
    let fl = (fu * fu + fw * fw).sqrt().max(1.0);
    let normal = (fu / fl, fw / fl);
    let tangent = (-normal.1, normal.0);
    let per_row = (n as f32 / 3.0).ceil().max(1.0) as usize;
    // Where kite i is in the flock (own frame), and how it shows.
    let flock_at = |i: usize| -> (f32, f32) {
        let bx = sh(id, i as i32, 1) * 2.0 - 1.0;
        let by = (sh(id, i as i32, 2) * 2.0 - 1.0) * (1.0 - 0.5 * bx * bx).sqrt();
        let s = rg.seed;
        let dx = (dft_sim::noise::fbm(s, bx as f64 * 0.9 + f.now * 0.22, by as f64 * 0.9, 2) as f32 - 0.5) * 1.4;
        let dy = (dft_sim::noise::fbm(s ^ 0x33, bx as f64 * 0.9, by as f64 * 0.9 + f.now * 0.19, 2) as f32 - 0.5) * 1.4;
        let (u, w) = (ru * (bx + dx), rw * (by + dy));
        if dish <= 0.0 {
            return (u, w);
        }
        let row = (i / per_row) as f32;
        let j = (i % per_row) as f32 - (per_row as f32 - 1.0) * 0.5;
        let x = j * 5.0 + (sh(id, i as i32, 3) - 0.5) * 1.5;
        // (A shallow dish: its rows bowed toward the focus, ragged.)
        let back = x * x / 260.0 - row * 3.2 + (sh(id, i as i32, 4) - 0.5) * 1.6;
        let (du, dw) = (tangent.0 * x - normal.0 * back, tangent.1 * x - normal.1 * back);
        (u + (du - u) * dish, w + (dw - w) * dish)
    };

    // The queen (Overclocked): an 11 x 5 kite near the middle carrying the graft.
    let queen = if oc && !flying_in {
        let q = (ru * 0.15 * (t * 0.13).sin(), rw * 0.3 + 2.0 * (t * 0.31).sin());
        let q = (q.0 * (1.0 - dish), q.1 * (1.0 - dish) + dish * -normal.1 * 4.0);
        Some(q)
    } else {
        None
    };

    let ships = crate::eships::ships_now();
    if std::env::var_os("DFT_RIGDBG").is_some() && (f.real_t * 2.0).fract() < 0.03 {
        let ss: Vec<String> = ships.iter().map(|s| { let l = local(f, s.mid); format!("{:.0},{:.0}{}", l.0, l.1, if s.ready { "" } else { "(building)" }) }).collect();
        let m = local(f, rg.mother);
        eprintln!("helios draw t{:.1}: ships at {:?} (own frame, m), mother {:.0},{:.0}, dish {:.2}, mark {:.0},{:.0}", f.now, ss, m.0, m.1, dish, fu, fw);
    }
    let mut flashes = 0;
    for i in 0..n {
        let (charge, t0) = rg.pts.get(i).copied().unwrap_or((0.0, -1.0));
        let mut at = flock_at(i);
        let mut show;
        let tilt = (t * (0.55 + 0.5 * sh(id, i as i32, 5)) + 6.28 * sh(id, i as i32, 6)).sin() * 0.7 + (t * (1.21 + 0.3 * sh(id, i as i32, 7)) + 2.0).sin() * 0.3;
        show = if tilt > 0.2 { Show::Face { flash: false } } else if tilt < -0.25 { Show::Back } else { Show::Edge };
        if dish > 0.5 {
            show = Show::Face { flash: false };
        }
        if let Show::Face { .. } = show {
            if sunlit && (at.0 - front).abs() < 3.0 + 2.0 * sh(id, i as i32, 8) {
                show = Show::Face { flash: true };
            }
        }
        if flying_in {
            // Down from (or up into) the mother swarm in a loose column behind its lead.
            let k = i as f32 / n as f32;
            at = ((sh(id, i as i32, 9) - 0.5) * 8.0, k * 50.0 + (sh(id, i as i32, 10) - 0.5) * 6.0);
            show = Show::Folded;
        } else if roosting && !elite {
            // Folding up for the night on a ship's back (else into the mother swarm).
            let k = ease(((f.now - rg.since) / 6.0) as f32);
            let near: Vec<&crate::eships::ShipNow> = ships.iter().filter(|s| s.ready && (s.mid.0 - f.x).hypot(s.mid.1 - f.y) < 320.0).collect();
            let spot = match near.get(i % near.len().max(1)) {
                Some(s) => {
                    let along = (-s.up.1, s.up.0);
                    let x = (sh(id, i as i32, 11) - 0.5) * s.len as f32 * 0.6;
                    (s.mid.0 + along.0 * x as f64 + s.up.0 * (s.len * 0.12 + 2.0), s.mid.1 + along.1 * x as f64 + s.up.1 * (s.len * 0.12 + 2.0))
                }
                None => {
                    let (sn, cs) = (f.angle as f64).sin_cos();
                    let x = (sh(id, i as i32, 12) as f64 - 0.5) * 60.0;
                    (rg.mother.0 + cs * x, rg.mother.1 + sn * x)
                }
            };
            let s = local(f, spot);
            at = (at.0 + (s.0 - at.0) * k, at.1 + (s.1 - at.1) * k);
            show = if k > 0.7 { Show::Folded } else { Show::Back };
        } else if t0 >= 0.0 {
            // Its dive to a ship, the dock, the discharge, and back.
            let s = (f.now - t0) as f32;
            let me = f.world(at.0, at.1);
            // (A ship's belly valve if one is near; else down into the mother swarm under it,
            // which holds energy itself.)
            let into_swarm = {
                let (s, c) = (f.angle as f64).sin_cos();
                (rg.mother.0 + c * at.0 as f64, rg.mother.1 + s * at.0 as f64)
            };
            let dock = crate::eships::ship_near(me).map(|(_, d, _)| d).filter(|d| (d.0 - me.0).hypot(d.1 - me.1) < 260.0).unwrap_or(into_swarm);
            let d = local(f, dock);
            let (k, docked) = if s < 4.0 {
                (ease(s / 4.0), false)
            } else if s < 5.0 {
                (1.0, true)
            } else {
                (1.0 - ease((s - 5.0) / 4.0), false)
            };
            let dip = -14.0 * (k * std::f32::consts::PI).sin() * if s < 4.0 { 1.0 } else { -0.5 };
            at = (at.0 + (d.0 - at.0) * k, at.1 + (d.1 - at.1) * k + dip * (1.0 - k));
            if docked {
                show = Show::Folded;
                if charge > 0.0 || s < 4.6 {
                    // The discharge: a spark of the swarm's colour at the valve.
                    crate::fx::emit(dock.0, dock.1, 5.0, [f.lc[0] * 255.0, f.lc[1] * 255.0, f.lc[2] * 255.0], 0.8);
                }
            } else if s < 4.0 {
                show = Show::Edge;
            }
        }
        let (wx, wy) = f.world(at.0, at.1);
        let p = v.to_screen(wx, wy);
        let mut pen = Pen::new(&mut *pos, &mut *col, p, f.half, f.angle);
        // TEMPER on the kites round the queen.
        let temper = queen.and_then(|q| {
            let d = ((at.0 - q.0).powi(2) + (at.1 - q.1).powi(2)).sqrt() / 1.5;
            temper_at(d, g.bloom, id, i as i32, 0)
        });
        kite(&mut pen, f, id ^ i as u32, show, elite, temper, charge as f32);
        if let Show::Face { flash: true } = show {
            if flashes < 6 {
                crate::fx::emit(wx, wy, 6.0, [255.0, 250.0, 235.0], 0.5);
                flashes += 1;
            }
        }
    }

    if let Some(q) = queen {
        let (wx, wy) = f.world(q.0, q.1);
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(wx, wy), f.half, f.angle);
        let (ju, jw) = (g.shudder.0, g.shudder.1);
        let rows = ["   #####   ", " ######### ", "###########", " ######### ", "   #####   "];
        for (r, line) in rows.iter().enumerate() {
            for (c, ch) in line.bytes().enumerate() {
                if ch == b' ' {
                    continue;
                }
                let (u, w) = (c as i32 - 5, 2 - r as i32);
                let d = ((u as f32 - 2.0).powi(2) + (w as f32).powi(2)).sqrt();
                let colour = match temper_at(d, g.bloom * 0.5, id, u, w) {
                    Some(tc) => grain(tc, id, u, w),
                    None if r == 2 => c3(BONE, 1.0),
                    None => grain(MEMBRANE, id, u, w),
                };
                pen.block(u as f32 + ju, w as f32 + jw, colour);
            }
        }
        draw_graft(&mut pen, f, &g, id, 0 + ju as i32, -1 + jw as i32, 4);
        if dish > 0.3 {
            // The filament to the dish's middle (its working part).
            draw_filament(&mut pen, f, &g, (2, 3), ((-q.0) as i32, (-q.1) as i32));
        }
    }

    // BURNING GLASS: the beam, a contiguous run of blocks from the dish to the focus.
    if dish > 0.6 {
        let len = fl;
        let steps = (len * 2.0).ceil() as i32;
        let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
        let surge = g.surging;
        for st in 0..=steps {
            let s = st as f32 / steps as f32;
            let (x, y) = (fu * s, fw * s);
            // (3 wide at the dish, 1 at the focus; its edge blocks flickering.)
            let hw = 1.5 * (1.0 - s) + 0.4 + if surge { 0.5 } else { 0.0 };
            let mut o = -hw;
            while o <= hw + 0.01 {
                let (u, w) = ((x + tangent.0 * o).round() as i32, (y + tangent.1 * o).round() as i32);
                let core = o.abs() < 0.6;
                let flick = sh(id, u + (t * 9.0) as i32, w) < 0.25;
                let colour = if core { c3(crate::eships::FIRE[0], 1.0) } else if flick { c3(crate::eships::FIRE[2], 1.0) } else { c3(crate::eships::FIRE[1], 1.0) };
                pen.block(u as f32, w as f32, colour);
                o += 0.5;
            }
        }
        drop(pen);
        crate::fx::emit(rg.mark.0, rg.mark.1, 16.0, [255.0, 235.0, 180.0], 1.6);
        let (ox, oy) = f.world(0.0, 0.0);
        crate::fx::emit(ox, oy, 10.0, [255.0, 245.0, 220.0], 0.6);
        let on_furnace = (rg.mark.0 - rg.goal.0).hypot(rg.mark.1 - rg.goal.1) < 8.0;
        if !on_furnace {
            // Scorching the ground: sparks and smoke where it falls.
            crate::fx::spark(rg.mark.0, rg.mark.1, 2, [255.0, 200.0, 120.0], 18.0);
            crate::smoke::wisp(rg.mark.0, rg.mark.1, f.now, 1.0, 0.0, 0.0);
            crate::fx::glow(rg.mark.0 - 1.5, rg.mark.1 - 1.5, 3.0, 1.0, [255.0, 140.0, 60.0], 1.0);
        }
    }
    let _ = OIL;
}

/// One kite, its middle at the pen's origin: a stepped 5 x 3 lozenge (front at +u).
fn kite(pen: &mut Pen, f: &Frame, id: u32, show: Show, elite: bool, temper: Option<[f32; 3]>, charge: f32) {
    let _ = f;
    match show {
        Show::Folded => {
            for u in -1..=1 {
                pen.block(u as f32, 0.0, if u == 0 { c3(BONE, 0.9) } else { grain(MEMBRANE, id, u, 0) });
            }
            if elite {
                pen.block(0.0, -1.0, f.light(0.9));
            }
        }
        Show::Edge => {
            for u in -2..=2 {
                pen.block(u as f32, 0.0, if u == 0 { c3(OIL_SHEEN, 1.0) } else { grain(STEEL[2], id, u, 0) });
            }
            if elite {
                pen.block(0.0, -1.0, f.light(0.9));
            }
        }
        Show::Face { flash } => {
            for w in -1..=1i32 {
                let half: i32 = if w == 0 { 2 } else { 1 };
                for u in -half..=half {
                    let c = if flash {
                        c3(STEEL[0], 1.28)
                    } else if let Some(tc) = temper {
                        grain(tc, id, u, w)
                    } else if w == 1 {
                        // The sky above, in polished steel: its lightest step, cool.
                        let k = 0.95 + 0.1 * sh(id, u, w);
                        lin(STEEL[0][0] * 0.92 * k, STEEL[0][1] * 0.97 * k, STEEL[0][2] * 1.04 * k)
                    } else if w == 0 {
                        grain(STEEL[1], id, u, w)
                    } else {
                        // The ground below, warm and dark.
                        let k = 0.95 + 0.1 * sh(id, u, w);
                        lin(STEEL[2][0] * 0.9 * k, STEEL[2][1] * 0.8 * k, STEEL[2][2] * 0.68 * k)
                    };
                    pen.block(u as f32, w as f32, c);
                }
            }
            if elite {
                // The raised leading edge, its lit lip.
                for u in -1..=1 {
                    pen.block(u as f32, 2.0, c3(STEEL[0], 1.15));
                }
                pen.block(0.0, -2.0, f.light(0.6 + 0.4 * charge.min(10.0) / 10.0));
            }
        }
        Show::Back => {
            for w in -1..=1i32 {
                let half: i32 = if w == 0 { 2 } else { 1 };
                for u in -half..=half {
                    let c = if w == 0 && u.abs() <= 1 {
                        c3(BONE, 0.95 + 0.1 * sh(id, u, w))
                    } else if w == 0 {
                        c3(OIL_SHEEN, 0.9)
                    } else if elite && sh(id ^ 0xE11E, 0, 0) < 0.4 {
                        grain(PRIMER[2], id, u, w)
                    } else {
                        grain(MEMBRANE, id, u, w)
                    };
                    pen.block(u as f32, w as f32, c);
                }
            }
            if elite {
                for u in -1..=1 {
                    pen.block(u as f32, 2.0, c3(STEEL[0], 1.15));
                }
                pen.block(0.0, -2.0, f.light(0.6 + 0.4 * charge.min(10.0) / 10.0));
            }
        }
    }
    let _ = TEMPER;
}
