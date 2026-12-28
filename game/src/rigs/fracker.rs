//! The fracker, "the Lichtenberg squid" (docs/art-direction/2026-12-28-unit-
//! set/direction.md): a 20 x 12 burrower, an OIL blue-black mantle ribbed
//! like a squid's, a 6-block drill nose, a spool belly with its tentacles
//! coiled round it, yellow explosive stains streaking down from the ports.
//! It bores nose first (the sim throws the spoil), creeps its tentacles out
//! sideways through the ground, lit only by the explosive in them (the
//! fissure charge's light), backs up its bore and stands on emptied hose
//! stubs, holds a beat with every tentacle pulsing full, and fires: from
//! there the fissure charge's own drawing runs (game/src/fissure.rs, from the
//! same shape: `Fissures::sideways`). A courier rope from the mother swarm
//! brings it new tentacles.
//!
//! Elite (the heavier nose cone): a bigger nose of hardened STEEL, the mantle
//! raised 2 with a lit STEEL lip, refit plates, BRASS collars on the stubs, a
//! second lamp. Overclocked (CREEP): the graft on the mantle, its TEMPER, a
//! filament to the spool; its fields go on slumping (the sim's), still lit
//! along the old tentacle lines, dust leaping where each slow wave rolls.

use super::*;
use crate::parts::{BRASS, OIL, OIL_SHEEN, PRIMER, STEEL, VERDI};
use dft_sim::swarm::{Fissures, FISSURE_GROUND_N};

/// The explosive's light, as the fissure charge's (fissure.rs GEL_FRONT/BACK).
const GEL_FRONT: [f32; 3] = [235.0, 215.0, 95.0];
const GEL_BACK: [f32; 3] = [160.0, 160.0, 40.0];
/// A yellow stain of it, dried on the hull (FIRE's pale steps, dulled).
const STAIN: [f32; 3] = [0.72, 0.64, 0.3];

thread_local! {
    /// Each field's tentacles, by seed (worked out once, as fissure.rs does).
    static SHAPES: std::cell::RefCell<std::collections::HashMap<u64, std::rc::Rc<Fissures>>> = Default::default();
}

/// The CREEP waves already given their dust (rig, wave time): one for the game, not one a thread
/// (the draw system runs on any thread; the performance critic, 28 Dec).
static WAVES: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<(u32, u64)>>> = std::sync::LazyLock::new(Default::default);

/// The field in its points (dft-sim units/rig_fracker.rs, `frack_numbers`):
/// its tentacles, built from the same numbers as the sim's.
fn shape(rg: &RigView) -> Option<std::rc::Rc<Fissures>> {
    const GROUND: usize = 3;
    let p = &rg.pts;
    if p.len() < GROUND + FISSURE_GROUND_N / 2 {
        return None;
    }
    let seed = (p[0].0 as u64) | ((p[0].1 as u64) << 32);
    let (reach, depth) = p[1];
    let n = p[2].0 as usize;
    let mut ground = [0.0f32; FISSURE_GROUND_N];
    for k in 0..FISSURE_GROUND_N / 2 {
        ground[2 * k] = p[GROUND + k].0 as f32;
        ground[2 * k + 1] = p[GROUND + k].1 as f32;
    }
    let tip = rg.goal;
    Some(SHAPES.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 16 {
            m.clear();
        }
        m.entry(seed ^ tip.0.to_bits().rotate_left(7) ^ tip.1.to_bits()).or_insert_with(|| std::rc::Rc::new(Fissures::sideways(tip, reach, seed, &ground, n, depth))).clone()
    }))
}

/// A point `s` m along a tentacle (None past its ends).
fn at_s(path: &[((f64, f64), f64)], s: f64) -> Option<(f64, f64)> {
    if path.len() < 2 || s < path[0].1 || s > path[path.len() - 1].1 {
        return None;
    }
    let k = path.partition_point(|q| q.1 <= s).clamp(1, path.len() - 1);
    let ((a, sa), (b, sb)) = (path[k - 1], path[k]);
    let f = ((s - sa) / (sb - sa).max(1e-9)).clamp(0.0, 1.0);
    Some((a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f))
}

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let elite = rg.tier != Tier::Normal;
    let oc = rg.tier == Tier::Overclocked;
    let g = graft_state(rg, f.now);
    let t = f.now as f32;
    let since = (f.now - rg.since) as f32;
    let flying = rg.state == dft_sim::swarm::RIG_DESCEND || rg.state == dft_sim::swarm::RIG_LEAVE;
    let below = matches!(rg.state, 3..=5);
    let spread_s = crate::tune::screen("fracker_spread_s", 6.0) as f32;
    // How far its tentacles have crept (0-1), and whether they are out in
    // the ground (spool empty, stubs hanging) or coiled on it.
    let crept = match rg.state {
        4 => ((rg.c + if rg.mood == 2 { 0.0 } else { (f.now - rg.t0).clamp(0.0, 1.0) as f32 }) / spread_s).clamp(0.0, 1.0),
        5 | 6 => 1.0,
        _ => 0.0,
    };
    // (Reloaded by the rope in its last seconds after the blast.)
    let empty = matches!(rg.state, 5 | 6) || (rg.state == 4 && crept > 0.15) || (rg.state == 7 && since < 6.5);
    let (ju, jw) = (g.shudder.0 as i32, g.shudder.1 as i32);
    // Depth of its nose tip under the mouth (m), drawn smoothly between the sim's seconds.
    let depth = if below {
        let rate = crate::tune::screen("fracker_burrow_mps", 2.5) as f32 * if elite { 1.25 } else { 1.0 };
        let k = (f.now - rg.t0).clamp(0.0, 1.0) as f32;
        match rg.state {
            3 => rg.b + rate * k * if rg.mood == 2 { 0.0 } else { 1.0 },
            5 => (rg.b - crate::tune::screen("fracker_depth_m", 20.0) as f32 * if elite { 1.6 } else { 1.0 } / 3.0 * k * if rg.mood == 2 { 0.0 } else { 1.0 }).max(0.0),
            _ => rg.b,
        }
    } else {
        0.0
    };

    // The tentacles in the ground: creeping out, then full and pulsing.
    if let Some(sh) = shape(rg).filter(|_| matches!(rg.state, 4..=6)) {
        tentacles(rg, f, v, &sh, crept, since, pos, col);
    }
    // CREEP: the old lines still lit, dust where each wave rolls.
    if oc {
        creep(rg, f, v, pos, col);
    }

    // The hull: in its own coordinates (u forward, w up from the stubs' feet).
    let lift = if flying { 2 } else if empty && !below { 4 } else { 0 };
    let spin = if rg.state == 3 { t * 9.0 } else { 0.0 };
    let mut pen = if below {
        Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle - std::f32::consts::FRAC_PI_2)
    } else {
        Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle)
    };
    let nose_tip = if elite { 10 } else { 9 };
    let put = |pen: &mut Pen, u: i32, w: i32, c: [f32; 4]| {
        if below {
            // Nose down its bore: its tip `depth` under the mouth.
            pen.block((u - nose_tip) as f32 + depth.round(), (w - 6 + jw) as f32, c);
        } else {
            pen.block(((u + ju) as f32) * f.face, (w + lift + jw) as f32, c);
        }
    };
    let n_ports = (rg.pts.get(2).map_or(6.0, |p| p.0) as i32).clamp(4, 10);
    // The mantle: tallest just behind its middle, tapering to a tail.
    let top_of = |u: i32| -> i32 {
        let base = 11 - ((-3 - u).max(0) as f32 * 0.6).round() as i32 - (u - 2).max(0);
        base + if elite && (-7..=2).contains(&u) { 2 } else { 0 }
    };
    let bottom_of = |u: i32| -> i32 { 5 + (-7 - u).max(0) };
    let graft_c = (-5.0f32, top_of(-5) as f32 - 1.0);
    let temper = |u: i32, w: i32| -> Option<[f32; 4]> {
        if !oc {
            return None;
        }
        let d = ((u as f32 - graft_c.0).powi(2) + (w as f32 - graft_c.1).powi(2)).sqrt();
        temper_at(d, g.bloom * 0.4, id, u, w).map(|c| grain(c, id, u, w))
    };
    for u in -10..=3 {
        let (lo, top) = (bottom_of(u), top_of(u));
        for w in lo..=top {
            let rib = (u + 10) % 3 == 0;
            let colour = if let Some(c) = temper(u, w) {
                c
            } else if elite && w == top && (-7..=2).contains(&u) {
                // The Elite's raised armour, its lip lit.
                grain(STEEL[0], id, u, w)
            } else if w == top {
                // The mantle's wet sheen along its crown.
                grain(OIL_SHEEN, id, u, w)
            } else if elite && w >= top - 2 && (-7..=2).contains(&u) && refit_plate(id, u, w) {
                grain(PRIMER[1], id, u, w)
            } else if rib {
                c3(OIL[1], 0.8 + 0.2 * sh(id, u, w))
            } else {
                c3(OIL[0], 1.0 + 0.35 * sh(id, u, w))
            };
            put(&mut pen, u, w, colour);
        }
    }
    // The tail fin: a squid's, a stepped flare past the mantle's tip.
    for u in -12..=-11 {
        let h = u + 13;
        for w in (8 - h)..=(8 + h) {
            let edge = w == 8 - h || w == 8 + h;
            put(&mut pen, u, w, if edge { grain(OIL_SHEEN, id, u, w) } else { c3(OIL[0], 1.2 + 0.3 * sh(id, u, w)) });
        }
    }
    // Ports along the mantle's flank, each with its stain streaking down.
    for k in 0..n_ports {
        let u = -8 + (k * 11) / (n_ports - 1).max(1);
        let pw = bottom_of(u) + 2;
        put(&mut pen, u, pw, c3(OIL[1], 0.4));
        let run = 1 + (sh(id, k, 9) * 3.0) as i32;
        for d in 1..=run {
            let fade = 1.0 - d as f32 * 0.18;
            put(&mut pen, u, pw - d, c3(STAIN, 0.55 * fade + 0.1 * sh(id, u, pw - d)));
        }
    }
    // The spool belly: a drum, its tentacles coiled round it (or bare when
    // they are out in the ground); the coils turn as it pays them out.
    for u in -6..=1 {
        let end = u == -6 || u == 1;
        for w in 1..=4 {
            if end && (w == 1 || w == 4) {
                continue;
            }
            let colour = if empty {
                if (-3..=-2).contains(&u) || end {
                    grain(STEEL[2], id, u, w)
                } else if w == 1 || w == 4 {
                    c3(OIL[1], 0.9)
                } else {
                    continue;
                }
            } else {
                let turn = if rg.state == 4 { (t * 6.0) as i32 } else { 0 };
                if (u + w * 2 + turn).rem_euclid(3) == 0 {
                    c3(STAIN, 0.5)
                } else {
                    c3(OIL[0], 1.2 + 0.4 * sh(id, u, w))
                }
            };
            put(&mut pen, u, w, colour);
        }
    }
    // The stubs: short hose legs under the spool, swinging as it crawls;
    // limp and longer, emptied, once its tentacles are in the ground.
    for (k, su) in [-5, -3, -1, 1].into_iter().enumerate() {
        // (Emptied: hanging 5-6 blocks to the ground, the body up on them.)
        let len = if empty && !below { 5 + (sh(id, k as i32, 5) * 2.0) as i32 } else if empty { 3 + (sh(id, k as i32, 5) * 4.0) as i32 } else { 2 };
        let swing = if rg.state == 2 { ((t * 4.0 + k as f32 * 1.7).sin() * 1.5).round() as i32 } else { 0 };
        for d in 0..len {
            let w = 1 - d - if empty { 0 } else { 0 };
            let u = su + if d == len - 1 { swing } else { 0 } + if empty && d == len - 1 { (sh(id, k as i32, 6) * 2.0) as i32 - 1 } else { 0 };
            let colour = if elite && d == 0 { c3(BRASS[1], 1.0) } else if empty && d == len - 1 { c3(STAIN, 0.4) } else { c3(OIL[1], 1.0 + 0.3 * sh(id, u, w)) };
            put(&mut pen, u, w, colour);
        }
    }
    // The drill nose: a cone of spiral flutes, spinning as it bores. The
    // Elite's bigger, of hardened STEEL.
    let base_h = if elite { 4.0 } else { 3.0 };
    let mid_w = 7.5;
    for u in 4..=nose_tip {
        let h = base_h * (1.0 - (u - 4) as f32 / (nose_tip - 3) as f32) + 0.5;
        let lo = (mid_w - h).round() as i32;
        let hi = (mid_w + h).round() as i32 - 1;
        for w in lo..=hi.max(lo) {
            let flute = ((u + w) as f32 + spin).rem_euclid(3.0) < 1.0;
            let colour = if elite {
                if flute { grain(STEEL[0], id, u, w) } else { grain(STEEL[1], id, u, w) }
            } else if flute {
                grain(STEEL[2], id, u, w)
            } else {
                c3(OIL[0], 1.4)
            };
            put(&mut pen, u, w, colour);
        }
    }
    // Lamps: one at the nose's root; the Elite's second on the mantle's back.
    put(&mut pen, 2, 9, f.light(1.0));
    put(&mut pen, 3, 9, f.light(1.0));
    if elite {
        put(&mut pen, -6, top_of(-6) - 2, f.light(0.9));
        put(&mut pen, -5, top_of(-5) - 2, f.light(0.9));
    }
    if oc {
        let (gu, gw) = (graft_c.0 as i32 - 2, graft_c.1 as i32 - 1);
        if below {
            // (Its pen draws in its own rotated frame: the graft drawn through it.)
            draw_graft(&mut pen, &Frame { face: 1.0, angle: f.angle - std::f32::consts::FRAC_PI_2, ..f.clone_for() }, &g, id, gu - nose_tip + depth.round() as i32, gw - 6 + jw, 5);
        } else {
            draw_graft(&mut pen, f, &g, id, gu + ju, gw + lift + jw, 5);
            draw_filament(&mut pen, f, &g, (gu + 2, gw), (-3, 3 + lift));
        }
    }
    drop(pen);

    // Dust round its mouth while it bores (the sim throws the spoil itself).
    if rg.state == 3 && rg.mood != 2 {
        let (mx, my) = rg.mark;
        crate::smoke::wisp(mx, my, f.now, 1.0, 0.3 * (sh(id, (t * 3.0) as i32, 1) as f64 - 0.5), 0.0);
    }
    // The reload: a loose rope of couriers down from the mother swarm,
    // bringing coils of new tentacles, then back up.
    if rg.state == 7 && (3.0..7.5).contains(&since) {
        reload_rope(rg, f, v, since - 3.0, pos, col);
    }
    let _ = VERDI;
}

impl Frame {
    /// A copy of this frame (to draw through another pen's turn).
    fn clone_for(&self) -> Frame {
        Frame { x: self.x, y: self.y, p: self.p, half: self.half, angle: self.angle, face: self.face, now: self.now, real_t: self.real_t, lc: self.lc, lamp: self.lamp, cell_px: self.cell_px }
    }
}

/// Its tentacles under the field (`crept` 0-1 of the way out): dark hose two
/// blocks thick (a branch one), lit only by the explosive in it, as the
/// fissure charge's cracks are; full (state 6), pulsing harder toward the
/// moment it fires.
#[allow(clippy::too_many_arguments)]
fn tentacles(rg: &RigView, f: &Frame, v: &View, sh_: &Fissures, crept: f32, since: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let longest = sh_.longest().max(1.0);
    let out = crept as f64 * longest;
    let full = rg.state == 6;
    let pulse = if full { 1.0 + 0.45 * (since * (12.0 + 14.0 * since)).sin().abs() } else if rg.state == 5 { 1.0 } else { 0.8 };
    let (sa, ca) = (f.angle as f64).sin_cos();
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
    let local = |p: (f64, f64)| -> (i32, i32) {
        let (dx, dy) = (p.0 - f.x, p.1 - f.y);
        ((dx * ca + dy * sa).round() as i32, (-dx * sa + dy * ca).round() as i32)
    };
    let mut seen = std::collections::HashSet::new();
    let mut lit = 0u32;
    for (i, path) in sh_.paths.iter().enumerate() {
        let (s0, s1) = (path[0].1, path[path.len() - 1].1);
        if out <= s0 {
            continue;
        }
        let thick = sh_.levels[i] == 0;
        let to = out.min(s1);
        let mut s = s0;
        while s <= to {
            let Some(p) = at_s(path, s) else { break };
            let (u, w) = local(p);
            if seen.insert((u, w)) {
                // The hose, its skin catching the explosive's light inside.
                let k = ((to - s) / (0.4 * longest)).clamp(0.0, 1.0) as f32;
                let glow = (1.0 - 0.5 * k) * pulse;
                let c = [GEL_FRONT[0] + (GEL_BACK[0] - GEL_FRONT[0]) * k, GEL_FRONT[1] + (GEL_BACK[1] - GEL_FRONT[1]) * k, GEL_FRONT[2] + (GEL_BACK[2] - GEL_FRONT[2]) * k];
                let crack = sh(rg.id ^ 0xC4AC, u, w) < 0.35;
                let colour = if crack { lin(c[0] / 255.0 * 0.8 * glow, c[1] / 255.0 * 0.8 * glow, c[2] / 255.0 * 0.6 * glow) } else { c3(OIL[1], 1.3) };
                pen.block(u as f32, w as f32, colour);
                if thick {
                    pen.block(u as f32, (w + 1) as f32, c3(OIL[0], 1.5));
                }
                if crack && lit % 3 == 0 {
                    crate::fx::emit(p.0, p.1, if thick { 3.5 } else { 2.2 }, c, 0.5 * glow * if thick { 1.0 } else { 0.6 });
                }
                lit += 1;
            }
            s += 0.7;
        }
        // Its head, boring on: a hot spark.
        if rg.state == 4 && out < s1 {
            if let Some(p) = at_s(path, out) {
                let (u, w) = local(p);
                pen.block(u as f32, w as f32, lin(1.0, 0.85, 0.55));
                crate::fx::emit(p.0, p.1, 3.0, [255.0, 200.0, 130.0], 0.4);
            }
        }
    }
    let _ = v;
}

/// CREEP's fields (points from index 51 on, three each: dft-sim
/// rig_fracker.rs): the last field's tentacle lines lit, faint and
/// flickering, until the next is laid out; dust leaping where each wave
/// rolls.
fn creep(rg: &RigView, f: &Frame, _v: &View, _pos: &mut [[f32; 3]], _col: &mut [[f32; 4]]) {
    const FROM: usize = 3 + FISSURE_GROUND_N / 2;
    if rg.pts.len() < FROM + 3 {
        return;
    }
    if matches!(rg.state, 7 | 2) {
        if let Some(sh_) = shape(rg) {
            for (i, path) in sh_.paths.iter().enumerate() {
                if sh_.levels[i] >= 2 {
                    continue;
                }
                let mut s = path[0].1;
                let end = path[path.len() - 1].1;
                let mut k = 0;
                while s <= end {
                    if let Some(p) = at_s(path, s) {
                        let fl = 0.5 + 0.5 * ((f.now * 1.3 + k as f64 * 0.7).sin() * (f.now * 3.1 + k as f64 * 1.9).sin()).abs() as f32;
                        crate::fx::emit(p.0, p.1, 5.0, [150.0, 235.0, 190.0], 0.7 * fl);
                    }
                    s += 3.0;
                    k += 1;
                }
            }
        }
    }
    let mut i = FROM;
    while i + 3 <= rg.pts.len() {
        let (c, (_, _), (front, last)) = (rg.pts[i], rg.pts[i + 1], rg.pts[i + 2]);
        let key = (rg.id, last.to_bits());
        if f.now - last < 1.0 && last > 0.0 && WAVES.lock().unwrap().insert(key) {
            let mut w = WAVES.lock().unwrap();
            if w.len() > 256 {
                w.clear();
            }
            drop(w);
            let ca = c.1.atan2(c.0);
            let rr = (c.0 * c.0 + c.1 * c.1).sqrt().max(1.0);
            for way in [-1.0, 1.0] {
                let a = ca + way * front / rr;
                let p = (a.cos() * rr, a.sin() * rr);
                for _ in 0..8 {
                    crate::fx::blast_dust(p.0, p.1, [120.0, 106.0, 90.0], 6.0, 8.0, 3.0);
                }
            }
        }
        i += 3;
    }
}

/// The reload rope (`s` s in, 0-4.5): couriers down from the mother swarm
/// carrying coils of hose (a block of the stain colour under each), then
/// back up empty. A loose stream, never one line.
fn reload_rope(rg: &RigView, f: &Frame, v: &View, s: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let top = rg.mother;
    let bottom = f.world(0.0, 14.0);
    let n = 14;
    for i in 0..n {
        let j = i as f32 / n as f32;
        // Down in the first half, up again after; each at its own place on the way.
        let (ph, loaded) = if s < 2.2 { ((s / 2.2 + j * 0.35).min(1.0) * 1.0 - j * 0.35, true) } else { (1.0 - ((s - 2.2) / 2.2 + j * 0.3).min(1.0), false) };
        if !(0.0..=1.0).contains(&ph) {
            continue;
        }
        let ph = ph as f64;
        let off = (sh(rg.id, i, 11) as f64 - 0.5) * 8.0 + 6.0 * (ph * std::f64::consts::PI).sin() * if i % 2 == 0 { 1.0 } else { -1.0 };
        let p = (top.0 + (bottom.0 - top.0) * ph, top.1 + (bottom.1 - top.1) * ph);
        let rr = (p.0 * p.0 + p.1 * p.1).sqrt().max(1.0);
        let side = (-p.1 / rr, p.0 / rr);
        let q = (p.0 + side.0 * off, p.1 + side.1 * off);
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(q.0, q.1), f.half, f.angle);
        pen.block(0.0, 0.0, lin(0.3, 0.31, 0.33));
        pen.block(1.0, 0.0, f.light(0.8));
        if loaded {
            pen.block(0.0, -1.0, c3(STAIN, 0.6));
            pen.block(1.0, -1.0, c3(OIL[1], 1.2));
        }
    }
}
