//! Express couriers, "the swift stream" (docs/art-direction/2026-12-28-unit-
//! set/direction.md; chimney swifts funnelling into a roost): the picture of
//! the sim's flow (dft-sim units/rig_express.rs). A dark corkscrew funnel of
//! empty couriers comes down from the mother swarm over the hot flock, peels
//! off in ropes to the waiting batches (where their clouds wait), and goes up
//! as a packed straight column, loaded with blocks of the ground's own
//! material and slower. Its foot is the roost, a low STEEL carapace where the
//! stream touches down (the rig itself).
//!
//! The two streams read apart by how they are lit and how they move (the
//! director's answer 2, 28 Dec: value alone fails against black space). Down:
//! dark darts (OIL wings, STEEL[2] at most) with their one swarm-colour lamp
//! lit, winding fast down a funnel that narrows from 30 m to 8 m: coloured
//! points spiralling in. Up: lamps off, a 2 x 2 block of the ground's own ore
//! under each, its top row lit by the light from above, climbing straight at
//! half the descent's speed and packed twice as dense: a warm column the
//! colour of ore. Every courier is its own speck (a loose stream, never one
//! cable: the 13 Dec ruling), each a little faster or slower than the next.
//!
//! Elite: the roost's crown raised with a lit STEEL lip, refit plates, BRASS
//! collars, a second lamp; every dart a STEEL crown and a second lamp; scouts
//! hover over the flocks whose queues are growing (the fix: it reads them),
//! and the column bends at the top to a cargo ship's hatch. Overclocked
//! THROAT: the funnel's last turns pack into a dark mouth of darts 20-40 m
//! across (no outline: E1), the column above it a fast dense throat; on a
//! surge the mouth widens and the cutters the sim inhales bend in from where
//! they worked, crumple in sparks at the mouth and tumble up the throat; on a
//! stall it chokes (shudders, retches spoil the sim throws). The roost carries
//! the infection (rigs.rs `draw_infection`: a knot on its flank, veins along
//! its ribs to the stream's touch-down).

use super::*;
use crate::parts::{BRASS, OIL, PRIMER, STEEL, TEMPER};


fn put(pen: &mut Pen, f: &Frame, u: i32, w: i32, c: [f32; 4]) {
    pen.block(u as f32 * f.face, w as f32, c);
}

/// A number in [0, 1) for courier `i` and salt `s` (the same every frame).
fn hr(id: u32, i: i32, s: i32) -> f32 {
    sh(id ^ 0xC0E1, i, s)
}

/// Packed RGB (+1) from the sim to a colour.
fn unpack(p: f64) -> Option<[f32; 3]> {
    if p < 1.0 {
        return None;
    }
    let v = (p - 1.0) as u32;
    Some([((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0])
}

/// One courier at world point `q`, heading `head` (0 up, 1 down, 2 along +u,
/// 3 along -u, in the stream's frame), loaded with `ore` or empty.
#[allow(clippy::too_many_arguments)]
fn courier(pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, v: &View, f: &Frame, q: (f64, f64), head: u8, ore: Option<([f32; 3], [f32; 3])>, dark: f32, elite: bool, id: u32, i: i32) {
    let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(q.0, q.1), f.half, f.angle);
    // (k along its axis tail to nose, l across.)
    let mut at = |k: i32, l: i32, c: [f32; 4]| {
        let (u, w) = match head {
            0 => (l, k),
            1 => (l, -k),
            2 => (k, l),
            _ => (-k, l),
        };
        pen.block(u as f32, w as f32, c);
    };
    let steel = |s: usize, k: f32| c3(STEEL[s], k * dark);
    let refit = elite && hr(id, i, 9) < 0.35;
    match ore {
        None => {
            // Empty, coming down: a dark dart, OIL wings swept back, STEEL[2] at most, its one
            // lamp lit at the nose (the far side of a turn dimmer, never out).
            at(0, -1, c3(OIL[0], 1.3));
            at(0, 1, c3(OIL[0], 1.3));
            at(0, 0, c3(OIL[1], 1.2));
            at(1, 0, if refit { c3(PRIMER[2], dark) } else { steel(2, 0.8) });
            at(1, 1, c3(OIL[0], 1.1));
            // (Its lamp two blocks at the nose, at full whatever the swarm's pulse: against black
            // space the lamps are the descent; each glimmers on its own.)
            let g = crate::lights::Lights::glimmer(f.real_t, id as u64 * 977 + i as u64);
            // (Packed into THROAT's mouth (`dark` under 0.35) most lamps are hidden by the next dart.)
            let packed = dark < 0.35 && hr(id, i, 12) < 0.75;
            let lamp = |k: f32| if packed { c3(OIL[0], 1.2) } else { c3(f.lc, k * (0.8 + 0.4 * g)) };
            at(2, 0, lamp(0.75 * (0.6 + 0.4 * dark)));
            at(3, 0, lamp(1.15 * (0.6 + 0.4 * dark)));
            if elite {
                // (The refit's crown, and a second lamp at the tail.)
                at(2, 1, steel(1, 0.9));
                at(0, 0, f.light(0.5 * dark.max(0.5)));
            }
        }
        Some((a, b)) => {
            // Loaded, going up: lamps off; a 2 x 2 block of the ore under it, its top row lit by
            // the light from above (+30), the dart a dark cap over it.
            for k in 0..2 {
                for l in -1..1 {
                    let c = if hr(id, i * 7 + k, l + 3) < 0.6 { a } else { b };
                    let top = l == 0;
                    let lift = if top { 30.0 / 255.0 } else { 0.0 };
                    let q = 0.9 + 0.12 * hr(id, i, k * 3 + l);
                    at(k, l, lin((c[0] * q + lift) * dark.max(0.7), (c[1] * q + lift) * dark.max(0.7), (c[2] * q + lift * 0.8) * dark.max(0.7)));
                }
            }
            at(0, 1, c3(OIL[0], 1.3));
            at(1, 1, if refit { c3(PRIMER[2], dark) } else { steel(2, 0.75) });
            at(2, 1, c3(OIL[0], 1.2));
            if elite {
                at(1, 2, steel(1, 0.9));
            }
        }
    }
}

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let elite = rg.tier != Tier::Normal;
    let oc = rg.tier == Tier::Overclocked;
    let g = graft_state(rg, f.now);
    let t = f.now;
    let foot = (f.x, f.y);
    let rr = (foot.0 * foot.0 + foot.1 * foot.1).sqrt().max(1.0);
    let up = (foot.0 / rr, foot.1 / rr);
    // (Along the ground, the stream frame's +u.)
    let side = ((f.angle as f64).cos(), (f.angle as f64).sin());
    let mother = rg.mother;
    let height = ((mother.0 - foot.0).hypot(mother.1 - foot.1)).max(20.0);
    // (The stream's axis runs from its foot to the mother swarm over it,
    // which may lean when the foot is past the swarm's end.)
    let ax = ((mother.0 - foot.0) / height, (mother.1 - foot.1) / height);
    let sx = (ax.1 * if side.0 * ax.1 - side.1 * ax.0 >= 0.0 { 1.0 } else { -1.0 }, -ax.0 * if side.0 * ax.1 - side.1 * ax.0 >= 0.0 { 1.0 } else { -1.0 });
    let at = |alt: f64, lat: f64| {
        // (Near the ground it stands up off it; higher, it leans to the swarm.)
        let k = (alt / 40.0).min(1.0);
        let a = (up.0 + (ax.0 - up.0) * k, up.1 + (ax.1 - up.1) * k);
        let s = (side.0 + (sx.0 - side.0) * k, side.1 + (sx.1 - side.1) * k);
        (foot.0 + a.0 * alt + s.0 * lat, foot.1 + a.1 * alt + s.1 * lat)
    };
    let flying = rg.state == dft_sim::swarm::RIG_DESCEND;
    let leaving = rg.state == dft_sim::swarm::RIG_LEAVE;
    let (aloft, served) = rg.pts.first().map_or((0.0, 0), |p| (p.0, rg.pts.get(1).map_or(0, |q| q.0 as usize)));
    let ore = rg.pts.get(2).and_then(|p| unpack(p.0).map(|a| (a, unpack(p.1).unwrap_or(a)))).unwrap_or(([0.45, 0.36, 0.28], [0.36, 0.3, 0.25]));
    let clouds: Vec<(f64, f64)> = rg.pts.iter().skip(4).take(served).copied().collect();
    let inhaled_at = rg.pts.get(1).map_or(-1e9, |q| if q.1 > 0.0 { q.1 } else { -1e9 });
    // How busy the stream is: a trickle with nothing waiting, thick over a jam.
    let busy = ((served as f64).min(1.0) * 0.6 + (aloft / 40_000.0).min(1.0) * 0.4 + rg.a as f64 / 20_000.0).clamp(0.15, 1.0);
    let busy = if flying || leaving { 0.5 } else { busy };
    let (ju, jw) = (g.shudder.0 as i32, g.shudder.1 as i32);

    // The roost: a low STEEL carapace where the stream touches down, ribs of
    // OIL, its lamp slit on top (Elite: crown raised 2 with a lit lip, refit
    // plates, BRASS collars, a second lamp).
    if !flying && !leaving {
        let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
        let gu = -12; // (The graft on its flank, off the axis.)
        for u in -11i32..12 {
            let x = u as f32 / 11.5;
            // (Lopsided: the hump nearer one end, a carapace not a dome.)
            let top = (6.0 * (1.0 - x * x).sqrt() * (1.0 - 0.25 * x)).round() as i32 + if elite && u.abs() <= 7 { 2 } else { 0 };
            for w in 0..=top {
                let d = (((u - gu) * (u - gu) + (w - 3) * (w - 3)) as f32).sqrt();
                let _ = d;
                let colour = if elite && w == top && u.abs() <= 7 {
                    grain(STEEL[0], id, u, w)
                } else if u.rem_euclid(4) == 0 && w >= 1 && w < top {
                    // Ribs.
                    if elite && w % 4 == 1 { grain(BRASS[1], id, u, w) } else { c3(STEEL[2], 0.6) }
                } else if elite && refit_plate(id, u, w) {
                    grain(PRIMER[1], id, u, w)
                } else if w == 0 {
                    c3(OIL[1], 1.2)
                } else {
                    grain(STEEL[(1 + (sh(id, u, w) * 1.9) as usize).min(2)], id, u, w)
                };
                put(&mut pen, f, u + ju, w + jw, colour);
            }
        }
        let lw = if elite { 8 } else { 6 };
        put(&mut pen, f, ju, lw + 1 + jw, f.light(1.0));
        put(&mut pen, f, 1 + ju, lw + 1 + jw, f.light(1.0));
        if elite {
            put(&mut pen, f, -8 + ju, 4 + jw, f.light(0.9));
            put(&mut pen, f, -7 + ju, 4 + jw, f.light(0.9));
        }
        if oc {
            // The infection: a knot low on its flank, a vein up the rib beside it and over the
            // crown to the lamp slit where the stream touches down, one along the skirt.
            let k = (gu + 3 + ju, 1 + jw);
            let rib: &[(i32, i32)] = &[(-8 + ju, 2 + jw), (-8 + ju, 5 + jw), (ju, lw + jw)];
            let skirt: &[(i32, i32)] = &[(4 + ju, 1 + jw)];
            draw_infection(&mut pen, f, &g, id, k, &[rib, skirt], false);
        }
        drop(pen);
    }

    // THROAT: the mouth's size (m across) and where it sits; it widens on a surge, pinches on a stall.
    let mouth_w: f64 = if oc { 30.0 + if g.surging { 10.0 } else { 0.0 } - if rg.mood == 2 { 8.0 } else { 0.0 } } else { 0.0 };
    let mouth_base = 6.0;
    let mouth_h = 16.0;

    // The funnel: empty couriers coming down fast in a narrowing corkscrew (30 m to 8 m), lamps
    // lit, the far side of each turn dimmer. THROAT: its last turns pack into a dark mouth of
    // darts, wide and dense, low over the roost.
    let n_down = ((if elite { 96.0 } else { 80.0 }) * busy) as i32;
    let v_down = if oc { 64.0 } else { 50.0 };
    let r_top = if oc { mouth_w * 0.5 + 8.0 } else { 30.0 };
    let r_bot = if oc { mouth_w * 0.5 } else { 8.0 };
    let bottom = if oc { mouth_base + mouth_h } else { 8.0 };
    let top = if flying { (rg.at(t).0 - mother.0).hypot(rg.at(t).1 - mother.1) } else { height };
    let span = (height - bottom).max(10.0);
    if !leaving {
        for i in 0..n_down {
            // (Three strands of a corkscrew, each its own pace, couriers bunching a little along
            // it: ribbons, not a scatter; two and a half turns, so the winding shows.)
            let strands = 3;
            let k = i % strands;
            let m = (n_down / strands).max(1);
            let j = i / strands;
            let sp = v_down * (0.88 + 0.24 * hr(id, k, 1) as f64);
            let s = ((j as f64 + 0.45 * hr(id, i, 2) as f64) / m as f64 + t * sp / span + hr(id, k, 6) as f64).fract();
            let alt = bottom + span * (1.0 - s);
            if flying && height - alt > top + 20.0 {
                continue;
            }
            let r = r_top + (r_bot - r_top) * s.powf(0.6);
            let th = k as f64 / strands as f64 * std::f64::consts::TAU + s * 2.5 * std::f64::consts::TAU + t * 0.9;
            let lat = r * th.sin() + (hr(id, i, 4) as f64 - 0.5) * 2.0;
            let depth = th.cos();
            let dark = if depth < 0.0 { 0.55 } else { 1.0 };
            let head = if th.cos() * th.sin() > 0.45 { if th.sin() > 0.0 { 3 } else { 2 } } else { 1 };
            courier(pos, col, v, f, at(alt, lat), head, None, dark, elite, id, i);
        }
        if oc && !flying && g.light > 0.0 {
            // The mouth: the funnel's last turns packed tight, a dark ring of darts wheeling over
            // the roost (its lamps the only light in it), lopsided, ragged.
            let n_mouth = 70 + if g.surging { 40 } else { 0 };
            for i in 0..n_mouth {
                let ii = 3000 + i;
                let s = hr(id, ii, 1) as f64;
                let alt = mouth_base + mouth_h * s.powf(0.8) + (hr(id, ii, 2) as f64 - 0.5) * 3.0;
                let r = (mouth_w * 0.5) * (0.35 + 0.65 * s) * (0.85 + 0.3 * hr(id, ii, 3) as f64) * if hr(id, ii, 7) < 0.5 { 1.0 } else { 0.85 };
                let spin = if g.surging { 2.2 } else { 1.4 };
                let th = hr(id, ii, 4) as f64 * std::f64::consts::TAU + t * spin * (1.0 + 0.3 * (1.0 - s));
                let depth = th.cos();
                let dark = if depth < 0.0 { 0.2 } else { 0.32 };
                let head = if th.sin() > 0.0 { 3 } else { 2 };
                courier(pos, col, v, f, at(alt, r * th.sin()), head, None, dark, elite, id, ii);
            }
        }
    }

    // The ropes: out to each served flock's waiting batch and back, loaded.
    if !flying && !leaving {
        for (j, &c) in clouds.iter().enumerate() {
            let base = at(bottom.min(10.0), 0.0);
            let mid = ((base.0 + c.0) * 0.5, (base.1 + c.1) * 0.5);
            let dist = (c.0 - base.0).hypot(c.1 - base.1);
            let lift = 14.0 + dist * 0.18;
            let m = (8.0 + dist / 10.0).min(22.0) as i32;
            let v_rope = if oc { 60.0 } else { 38.0 };
            for i in 0..m * 2 {
                let back = i % 2 == 1;
                let ii = i + j as i32 * 97;
                let sp = v_rope * (0.85 + 0.3 * hr(id, ii, 5) as f64);
                let s = ((i / 2) as f64 / m as f64 + 0.5 * hr(id, ii, 6) as f64 / m as f64 + t * sp / dist.max(10.0)).fract();
                let (p0, p2) = if back { (c, base) } else { (base, c) };
                // (Out low, back a little higher: two lanes, never one line.)
                let k = if back { lift + 8.0 } else { lift };
                let p1 = (mid.0 + up.0 * k, mid.1 + up.1 * k);
                let bz = |s: f64| {
                    let (a, b, cc) = ((1.0 - s) * (1.0 - s), 2.0 * (1.0 - s) * s, s * s);
                    (a * p0.0 + b * p1.0 + cc * p2.0, a * p0.1 + b * p1.1 + cc * p2.1)
                };
                let q = bz(s);
                let q2 = bz((s + 0.02).min(1.0));
                let d = ((q2.0 - q.0) * side.0 + (q2.1 - q.1) * side.1, (q2.0 - q.0) * up.0 + (q2.1 - q.1) * up.1);
                let head = if d.0.abs() > d.1.abs() { if d.0 * f.face as f64 > 0.0 { 2 } else { 3 } } else if d.1 > 0.0 { 0 } else { 1 };
                let jit = (hr(id, ii, 7) as f64 - 0.5) * 4.0;
                let q = (q.0 + up.0 * jit, q.1 + up.1 * jit);
                courier(pos, col, v, f, q, head, if back { Some(ore) } else { None }, if back { 1.0 } else { 0.65 }, elite, id, ii);
            }
            // A few hanging over the batch, taking its loads.
            for i in 0..5 {
                let ii = 900 + i + j as i32 * 31;
                let wob = ((t * (1.3 + hr(id, ii, 1) as f64)).sin() * 2.0, (t * (0.9 + hr(id, ii, 2) as f64)).cos() * 1.5);
                let q = (c.0 + side.0 * ((hr(id, ii, 3) as f64 - 0.5) * 16.0 + wob.0) + up.0 * (5.0 + wob.1), c.1 + side.1 * ((hr(id, ii, 3) as f64 - 0.5) * 16.0 + wob.0) + up.1 * (5.0 + wob.1));
                courier(pos, col, v, f, q, 1, if i % 2 == 0 { Some(ore) } else { None }, 0.85, elite, id, ii);
            }
        }
    }

    // The column: loaded couriers, lamps off, ore under each, climbing straight at half the
    // descent's speed, packed twice as dense and fat (Elite: it bends at the top to a cargo
    // ship's hatch). THROAT: a fast dense throat out of the mouth.
    let n_up = if flying { 0 } else { ((2.0 * n_down as f64) * (0.4 + 0.6 * (aloft / 30_000.0).min(1.0)) + 12.0).min(if oc { 260.0 } else { 200.0 }) as i32 };
    let v_up = if oc { 96.0 } else { v_down * 0.5 };
    let wide = if oc { 6.0 } else { 6.0 };
    let col0 = if oc { mouth_base + mouth_h - 2.0 } else { 6.0 };
    let cspan = (height - col0).max(10.0);
    let bend = if elite && !oc { 45.0 * f.face as f64 } else { 0.0 };
    for i in 0..n_up {
        let sp = v_up * (0.9 + 0.2 * hr(id, i + 5000, 1) as f64);
        let s = ((i as f64 + 0.7 * hr(id, i + 5000, 2) as f64) / n_up.max(1) as f64 + t * sp / cspan).fract();
        let alt = col0 + cspan * s;
        let drift = (t * 0.4 + hr(id, i, 8) as f64 * 6.0).sin() * 0.8;
        let lat = (hr(id, i + 5000, 3) as f64 - 0.5) * 2.0 * wide + drift + if s > 0.4 { bend * ((s - 0.4) / 0.6).powi(2) } else { 0.0 };
        let head = if bend != 0.0 && s > 0.8 { if bend > 0.0 { 2 } else { 3 } } else { 0 };
        courier(pos, col, v, f, at(alt, lat), head, Some(ore), 1.0, elite, id, i + 5000);
    }
    if oc && !flying && !leaving {
        // The cutters the sim inhaled (how many, and when): each bends in from where it worked
        // (15-26 m out) along a curling path into the mouth in a second, crumples there in
        // sparks, and its wreck tumbles up the throat.
        let since = t - inhaled_at;
        let n_in = rg.pts.get(3).map_or(0, |p| p.0 as i32).clamp(0, 4);
        if (0.0..2.6).contains(&since) {
            for i in 0..n_in {
                let side = if hr(id, i + 8000, 1) < 0.5 { 1.0 } else { -1.0 };
                let r0 = 15.0 + 11.0 * hr(id, i + 8000, 2) as f64;
                let a0 = 0.3 + 0.9 * hr(id, i + 8000, 3) as f64;
                let (alt, lat, tumble) = if since < 1.0 {
                    // (In along a curl: the radius falls as the time left squared, the angle sweeps.)
                    let k = since;
                    let r = r0 * (1.0 - k) * (1.0 - k) + mouth_w * 0.3 * k;
                    let a = a0 + 1.4 * k;
                    (2.0 + (mouth_base + mouth_h * 0.4 - 2.0) * k + r * a.sin() * 0.3, side * r * a.cos(), false)
                } else {
                    let k = since - 1.0;
                    (mouth_base + mouth_h * 0.4 + k * (30.0 + 20.0 * i as f64), (k * 9.0 + i as f64 * 2.1).sin() * 4.0, true)
                };
                let q = at(alt, lat);
                let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(q.0, q.1), f.half, f.angle);
                let spin = if tumble { ((since * 8.0 + i as f64) as i32).rem_euclid(2) } else { 0 };
                for k in 0..3 {
                    let (u, w) = if spin == 0 { (k - 1, 0) } else { (0, k - 1) };
                    pen.block(u as f32, w as f32, if tumble { c3(TEMPER[1], 0.8) } else { c3(STEEL[1], 0.9) });
                }
                pen.block(0.0, 0.0, if tumble { c3(OIL[0], 1.4) } else { f.light(1.0) });
                drop(pen);
                if (1.0..1.25).contains(&since) {
                    crate::fx::spark(q.0, q.1, 3, [255.0, 190.0, 110.0], 10.0);
                    crate::fx::emit(q.0, q.1, 5.0, [255.0, 200.0, 140.0], 0.6);
                }
            }
        }
    }
    // Elite: scouts over flocks whose queues are growing, the fix shown: a
    // pair hovering over each served cloud, high, lamps lit.
    if elite && !flying && !leaving {
        for (j, &c) in clouds.iter().enumerate() {
            for i in 0..2 {
                let ii = 7000 + i + j as i32 * 13;
                let wob = (t * (0.7 + 0.4 * hr(id, ii, 1) as f64)).sin() * 4.0;
                let q = (c.0 + up.0 * (26.0 + i as f64 * 5.0) + side.0 * (wob + i as f64 * 6.0 - 3.0), c.1 + up.1 * (26.0 + i as f64 * 5.0) + side.1 * (wob + i as f64 * 6.0 - 3.0));
                courier(pos, col, v, f, q, 2 + (i as u8 % 2), None, 1.0, true, id, ii);
            }
        }
    }
    // Dust where the stream's foot works: a near-grey wisp off the roost.
    if !flying && !leaving && busy > 0.4 {
        let (cx, cy) = f.world(0.0, 2.0);
        crate::smoke::wisp(cx, cy, f.now, 0.4 * busy as f32, f.face as f64, 0.0);
    }
}
