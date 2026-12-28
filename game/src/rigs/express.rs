//! Express couriers, "the swift stream" (docs/art-direction/2026-12-28-unit-
//! set/direction.md; chimney swifts funnelling into a roost): the picture of
//! the sim's flow (dft-sim units/rig_express.rs). A dark corkscrew funnel of
//! empty couriers comes down from the mother swarm over the hot flock, peels
//! off in ropes to the waiting batches (where their clouds wait), and goes up
//! as a packed straight column, loaded with blocks of the ground's own
//! material and slower. Its foot is the roost, a low STEEL carapace where the
//! stream touches down (the rig itself).
//!
//! Each courier: a 4 x 2 dart of bare STEEL with swept wing tips and one
//! lamp; loaded, 4 x 3, two rows of ore under it. Every courier is its own
//! speck (a loose stream, never one cable: the 13 Dec ruling), each a little
//! faster or slower than the next, so nothing repeats to the eye.
//!
//! Elite: the roost's crown raised with a lit STEEL lip, refit plates, BRASS
//! collars, a second lamp; every dart a STEEL crown and a second lamp; scouts
//! hover over the flocks whose queues are growing (the fix: it reads them),
//! and the column bends at the top to a cargo ship's hatch. Overclocked
//! THROAT: the funnel fuses into a dark mouth 20-40 m across edged in VAT, the
//! graft on the roost's flank with its TEMPER and a filament to the lip; it
//! swallows loads straight up in a dense ragged throat, flares on a surge
//! (wider, brighter, cutters tumbling in), chokes on a stall (shudders,
//! retches spoil the sim throws).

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
            at(0, 0, steel(2, 0.85));
            at(0, 1, steel(2, 0.85));
            at(1, 0, if refit { c3(PRIMER[1], dark) } else { steel(1, 1.0) });
            at(1, 1, steel(1, 0.9));
            at(2, 0, steel(1, 1.0));
            at(2, 1, f.light(if dark < 0.9 { 1.0 } else { 0.8 }));
            at(3, 0, if elite { steel(0, 1.25) } else { steel(1, 1.1) });
            if elite {
                // (A second lamp at the tail.)
                at(0, 1, f.light(0.6 * dark.max(0.5)));
            }
        }
        Some((a, b)) => {
            for k in 0..2 {
                for l in -1..2 {
                    let c = if hr(id, i * 7 + k, l + 3) < 0.6 { a } else { b };
                    at(k, l, c3(c, (0.85 + 0.2 * hr(id, i, k * 3 + l)) * dark.max(0.7)));
                }
            }
            at(2, -1, steel(2, 0.8));
            at(2, 0, if refit { c3(PRIMER[1], dark) } else { steel(1, 1.0) });
            at(2, 1, steel(2, 0.8));
            at(3, 0, f.light(0.9));
            if elite {
                at(3, 1, steel(0, 1.25));
                at(2, 1, f.light(0.6));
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
    let clouds: Vec<(f64, f64)> = rg.pts.iter().skip(3).take(served).copied().collect();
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
                let colour = if let Some(c) = if oc { temper_at(d, g.bloom * 0.7, id, u, w) } else { None } {
                    grain(c, id, u, w)
                } else if elite && w == top && u.abs() <= 7 {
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
            draw_graft(&mut pen, f, &g, id, gu - 2 + ju, 1 + jw, 5);
        }
        drop(pen);
    }

    // THROAT: the fused mouth over the roost.
    let mouth_w: f64 = if oc { 32.0 + if g.surging { 8.0 } else { 0.0 } - if rg.mood == 2 { 6.0 } else { 0.0 } } else { 0.0 };
    let mouth_h = 16.0;
    let mouth_base = 7.0;
    if oc && !flying && !leaving && g.light > 0.0 {
        let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
        let half = (mouth_w * 0.5) as i32;
        for w in 0..mouth_h as i32 {
            let k = w as f64 / mouth_h;
            // (Lopsided: one lip higher and thicker than the other.)
            let hw = 4.0 + (mouth_w * 0.5 - 4.0) * k.powf(1.4);
            let lip = 3 + (k * 3.0) as i32;
            for u in -half - 2..=half + 2 {
                let du = u as f64;
                let skew = if u < 0 { 1.0 } else { 0.85 };
                let out = hw * skew;
                if du.abs() > out + 0.5 {
                    continue;
                }
                let edge = du.abs() > out - lip as f64;
                let rim = w == mouth_h as i32 - 1 || (w == mouth_h as i32 - 2 && sh(id, u, 77) < 0.5);
                let colour = if edge && rim {
                    c3(VAT[if sh(id, u, w) < 0.4 { 0 } else { 1 }], 0.7 + 0.4 * g.light)
                } else if edge && sh(id ^ 0x77, u / 2, w) < 0.18 {
                    c3(VAT[2], 0.6 + 0.5 * g.light)
                } else if edge {
                    // Fused couriers, wing to wing: dark steel with seams.
                    // (Each courier's lamp lit along the lip: it reads against
                    // the black.)
                    if (u + 2 * w).rem_euclid(5) == 0 { f.light(0.8) } else if (u + w) % 3 == 0 { c3(OIL[0], 1.3) } else { grain(STEEL[(1 + (sh(id, u, w) * 1.5) as usize).min(2)], id, u, w) }
                } else {
                    // The throat's dark, streaks rising through it.
                    let streak = ((w as f64 * 0.35 - t * 6.0 + hr(id, u, 3) as f64 * 9.0).rem_euclid(3.0)) < 0.5;
                    if streak { c3(STEEL[2], 0.45) } else { c3(OIL[1], 0.8) }
                };
                put(&mut pen, f, u + ju, mouth_base as i32 + w + jw, colour);
            }
        }
        // The filament from the graft to the lip.
        draw_filament(&mut pen, f, &g, (-11, 6), (-half, mouth_base as i32 + 6));
        drop(pen);
        let (lx, ly) = f.world(0.0, (mouth_base + mouth_h) as f32);
        crate::fx::emit(lx, ly, 18.0 + if g.surging { 12.0 } else { 0.0 }, [150.0, 235.0, 190.0], 0.5 * g.light * if g.surging { 1.6 } else { 1.0 });
    }

    // The funnel: empty couriers coming down in a narrowing corkscrew, the
    // far side of each turn darker. (THROAT: fused below; they pour in
    // straight.)
    let n_down = ((if elite { 90.0 } else { 76.0 }) * busy) as i32;
    let v_down = if oc { 70.0 } else { 45.0 };
    let r_top = if oc { mouth_w * 0.5 + 10.0 } else { 38.0 };
    let r_bot = if oc { mouth_w * 0.4 } else { 5.0 };
    let bottom = if oc { mouth_base + mouth_h } else { 8.0 };
    let top = if flying { (rg.at(t).0 - mother.0).hypot(rg.at(t).1 - mother.1) } else { height };
    let span = (height - bottom).max(10.0);
    if !leaving {
        for i in 0..n_down {
            // (Three strands of a corkscrew, each its own pace, couriers
            // bunching a little along it: ribbons, not a scatter.)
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
            let r = r_top + (r_bot - r_top) * s.powf(0.7);
            let th = k as f64 / strands as f64 * std::f64::consts::TAU + s * 3.0 * std::f64::consts::TAU + t * 0.9;
            let lat = r * th.sin() + (hr(id, i, 4) as f64 - 0.5) * 2.0;
            let depth = th.cos();
            let dark = if depth < 0.0 { 0.45 } else { 0.75 };
            let head = if th.cos() * th.sin() > 0.45 { if th.sin() > 0.0 { 3 } else { 2 } } else { 1 };
            courier(pos, col, v, f, at(alt, lat), head, None, dark, elite, id, i);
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

    // The column: loaded couriers packed in a straight column going up,
    // slower (Elite: it bends at the top to a cargo ship's hatch). THROAT: a
    // dense ragged throat of them, fast.
    let n_up = if flying { 0 } else { (8.0 + (aloft / 12_000.0).sqrt() * 6.0).min(if oc { 200.0 } else { 80.0 }) as i32 };
    let v_up = if oc { 96.0 } else { 24.0 };
    let wide = if oc { 5.0 } else { 4.5 };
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
        // Cutters inhaled in the last 2 s tumble up the throat.
        let since = t - inhaled_at;
        if (0.0..2.0).contains(&since) {
            for i in 0..3 {
                let alt = mouth_base + since * (30.0 + 20.0 * i as f64);
                let lat = (since * 9.0 + i as f64 * 2.1).sin() * 6.0;
                let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(at(alt, lat).0, at(alt, lat).1), f.half, f.angle);
                let spin = ((since * 8.0 + i as f64) as i32).rem_euclid(2);
                for k in 0..3 {
                    let (u, w) = if spin == 0 { (k - 1, 0) } else { (0, k - 1) };
                    pen.block(u as f32, w as f32, c3(TEMPER[1], 0.9));
                }
                pen.block(0.0, 0.0, f.light(1.0));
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
