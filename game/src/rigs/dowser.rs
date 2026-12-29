//! The dowser, "the Anvil-head" (docs/art-direction/2026-12-28-unit-set/
//! direction.md): a 22 x 16 walker, a bronze carapace on four RUST legs, a
//! 9 x 7 BRASS anvil head with VERDI in its recesses on a three-segment
//! neck. It rears the head 15-18 m and slams it down; the sim sinks the
//! ground under the plate and crunches a little loose. The wave is never
//! drawn as rings (habit 30): where its front runs out along the ground the
//! ground's own blocks jolt a block and settle, and dust leaps; under the
//! ground it shows only as the fog peeling back, in lobes, further through
//! hard rock (`charts`, which game/src/fog.rs marks through rigs.rs).
//!
//! Elite (the listening ear): the carapace raised 2 with a lit STEEL lip,
//! refit plates, BRASS collars at the knees, a second lamp, and the ear plate
//! behind the head; a Heart heard answers each slam with a pulse of its own
//! light. Overclocked (ECHO): the infection (a knot sunk in the carapace, VAT
//! veins down its seams and up the neck to the anvil, heat streaks); on a
//! surge one slam's front runs out over a huge area (the sim's reach), and
//! the slam kills cutters near it.
//!
//! The slam (the cinematic critic, 28 Dec: it landed with nothing): dust out
//! from under the plate a little at a time for half a second, the camera
//! jolted, and along the front as it runs the ground's own blocks jolt
//! (`DowserJolt` on the lever) and blocks of it leap and fall back, with a
//! little dust (small pours spread over the run: eight at once and one every
//! 4 m filled the smoke's cells to a flat box; the art critic).

use super::*;
use crate::parts::{BRASS, OIL, PRIMER, RUST, STEEL, VERDI};

/// The rays the sim works the wave's front out on (rig_dowser.rs DOWSE_RAYS).
const RAYS: usize = 25;

/// Per dowser: how far its last wave's front had got when last drawn, and which slam that was
/// (its time's bits), so dust leaps once a place. (One for the game, not one a thread: the draw
/// system runs on any thread of the pool, and a thread's own copy gave a slam its dust twice;
/// the performance critic, 28 Dec.)
static FRONT: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<u32, (u64, f64)>>> = std::sync::LazyLock::new(Default::default);

/// How long a slam's wave takes to run out to its reach `a` (s).
fn wave_s(a: f64) -> f64 {
    1.0 + a / 1500.0
}

/// The wave's reach toward angle `th` (from straight down toward the body's
/// anticlockwise way), as a share of its reach.
fn lobe(rg: &RigView, th: f64) -> f64 {
    if rg.pts.len() < RAYS {
        return 1.0;
    }
    let x = ((th + std::f64::consts::FRAC_PI_2) / std::f64::consts::PI * (RAYS - 1) as f64).clamp(0.0, (RAYS - 1) as f64);
    let i = (x.floor() as usize).min(RAYS - 2);
    let f = x - i as f64;
    rg.pts[i].1 * (1.0 - f) + rg.pts[i + 1].1 * f
}

/// The cells (`cell` m a side) the wave lifts the fog over this frame: the
/// half-shell between where its front was (the last slam's reach, or a
/// little behind the front) and where it is now, lobed by the rock.
pub fn charts(rg: &RigView, now: f64, cell: f64, out: &mut Vec<(i64, i64)>) {
    if rg.d <= 0.0 || rg.a <= 0.0 {
        return;
    }
    let (a, b) = (rg.a as f64, rg.b as f64);
    let dur = wave_s(a);
    let k = (now - rg.d as f64) / dur;
    if !(0.0..=1.3).contains(&k) {
        return;
    }
    // (The wave sweeps out from the plate every slam: what it passes is
    // marked again, harmlessly; held to the last slam's reach as an inner
    // edge, a slam whose lobes differed left uncharted crescents.)
    let _ = b;
    let front = a * k.min(1.0);
    // (The ground the front crossed in the last tenth of a second: each ring marked a few frames,
    // not eighteen; an echo's scan was some 300k cells a frame; the performance critic, 28 Dec.)
    let band = (2.0 * cell).max(a / dur * 0.1);
    let inner = (front - band).max(0.0);
    if front <= inner {
        return;
    }
    let s = rg.mark;
    let rr = (s.0 * s.0 + s.1 * s.1).sqrt().max(1.0);
    let up = (s.0 / rr, s.1 / rr);
    let side = (-up.1, up.0);
    let most = front * 1.3;
    // (The lobes run 0.7 to 1.3 of the reach.)
    let lo = inner * 0.7;
    let lo_hi = (lo * lo, most * most);
    let n = (most / cell).ceil() as i64 + 1;
    let (cx, cy) = ((s.0 / cell).floor() as i64, (s.1 / cell).floor() as i64);
    for j in -n..=n {
        // (Each row only across the ring: its cells inside the inner circle skipped whole.)
        let y = (cy + j) as f64 * cell + 0.5 * cell - s.1;
        let y2 = y * y;
        if y2 > lo_hi.1 {
            continue;
        }
        let x_out = (lo_hi.1 - y2).sqrt();
        let x_in = if y2 < lo_hi.0 { (lo_hi.0 - y2).sqrt() } else { -1.0 };
        let i_lo = ((s.0 - x_out) / cell).floor() as i64 - cx - 1;
        let i_hi = ((s.0 + x_out) / cell).ceil() as i64 - cx + 1;
        for i in i_lo..=i_hi {
            let p = ((cx + i) as f64 * cell + 0.5 * cell, (cy + j) as f64 * cell + 0.5 * cell);
            let d = (p.0 - s.0, p.1 - s.1);
            if x_in > 0.0 && d.0.abs() < x_in - cell {
                continue;
            }
            let dz = d.0 * up.0 + d.1 * up.1;
            if dz > cell {
                continue;
            }
            let d2 = d.0 * d.0 + d.1 * d.1;
            if d2 > lo_hi.1 || d2 < lo_hi.0 {
                continue;
            }
            let dx = d.0 * side.0 + d.1 * side.1;
            let th = dx.atan2(-dz).clamp(-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2);
            let r = d2.sqrt() / lobe(rg, th);
            if r >= inner && r <= front {
                out.push((cx + i, cy + j));
            }
        }
    }
    // The Elite's Heart, heard: the fog lifts round it as the wave gets there.
    if rg.pts.get(RAYS + 1).is_some_and(|h| h.0 > 0.5) && k <= 1.0 {
        let (hx, hy) = ((rg.goal.0 / cell).floor() as i64, (rg.goal.1 / cell).floor() as i64);
        for j in -2..=2 {
            for i in -2..=2 {
                out.push((hx + i, hy + j));
            }
        }
    }
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let elite = rg.tier != Tier::Normal;
    let oc = rg.tier == Tier::Overclocked;
    let g = graft_state(rg, f.now);
    let t = f.now as f32;
    let since = (f.now - rg.since) as f32;
    let flying = rg.state == dft_sim::swarm::RIG_DESCEND || rg.state == dft_sim::swarm::RIG_LEAVE;
    let walking = rg.state == 3;
    let (ju, jw) = (g.shudder.0 as i32, g.shudder.1 as i32);
    // The head's pose: 0 at rest (hanging low before it), 1 reared, -1
    // slammed (its plate a block into the ground).
    let rear_s = 2.0 / crate::tune::screen("dowser_rate", 1.0).max(0.1) as f32;
    let pose = match rg.state {
        1 => {
            let k = ease(since / (rear_s * 0.8));
            // (Held at the top, trembling with the strain: a block, irregular.)
            let tremble = if k >= 1.0 && (sh(id, (t * 7.0) as i32, 2) < 0.3) { 0.06 } else { 0.0 };
            k - tremble
        }
        2 => {
            if since < 0.12 {
                1.0 - 2.0 * (since / 0.12)
            } else if since < 0.9 {
                -1.0
            } else {
                -1.0 + ease((since - 0.9) / 1.2)
            }
        }
        _ => 0.0,
    };
    let reared = pose.max(0.0);
    let slammed = (-pose).max(0.0);
    // The body sits back as it rears, drops as it slams.
    let lift = if flying { 3 } else { 0 } + (reared * 1.5).round() as i32 - (slammed * 1.0).round() as i32;
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
    let put = |pen: &mut Pen, u: i32, w: i32, c: [f32; 4]| pen.block(((u + ju) as f32) * f.face, (w + jw) as f32, c);

    // Legs: four RUST legs, the far pair a step darker; thigh up to a raised
    // knee with a sinew joint, shin down to a claw; stepping as it walks,
    // braced wider as it slams.
    let brace = (slammed * 1.0).round() as i32;
    for (k, (hip_u, foot_u, far)) in [(-6, -12, true), (1, 7, true), (-5, -11, false), (2, 9, false)].into_iter().enumerate() {
        let dark = if far { 0.72 } else { 1.0 };
        let step = if walking { ((t * 4.5 + k as f32 * 1.6).sin() * 2.0).round() as i32 } else { 0 };
        let lift_foot = if walking && ((t * 4.5 + k as f32 * 1.6).cos() > 0.3) { 1 } else { 0 };
        let foot = (foot_u + step + if foot_u > 0 { brace } else { -brace }, lift_foot + if flying { 3 } else { 0 });
        let hip = (hip_u, 7 + lift);
        // (The knee high and out past the foot's line: an insect's leg, not a post.)
        let knee = (hip.0 + (foot.0 - hip.0) * 2 / 3, hip.1 + 4 - (reared * 1.0) as i32);
        pen.line(((hip.0 * f.face as i32) + ju, hip.1 + jw), ((knee.0 * f.face as i32) + ju, knee.1 + jw), |i, u, w| if i % 3 == 0 { c3(OIL[0], 1.6 * dark) } else { c3(RUST[1 + (sh(id, u, w) * 2.0) as usize], dark) });
        pen.line(((knee.0 * f.face as i32) + ju, knee.1 + jw), ((foot.0 * f.face as i32) + ju, foot.1 + jw), |_, u, w| c3(RUST[2 + (sh(id, u, w) * 1.9) as usize], dark));
        put(&mut pen, knee.0, knee.1, if elite { c3(BRASS[1], dark) } else { c3(OIL[1], 1.5 * dark) });
        put(&mut pen, knee.0, knee.1 + 1, c3(RUST[1], dark));
        put(&mut pen, foot.0 + 1, foot.1, c3(RUST[3], dark));
    }

    // The carapace: a bronze dome, VERDI in its seams and recesses.
    let top_of = |u: i32| -> i32 {
        let x = u as f32 + 2.5;
        (12.5 - x * x / 10.0).round() as i32 + if elite && (-7..=1).contains(&u) { 2 } else { 0 }
    };
    let graft_c = (-4.0f32, top_of(-4) as f32 - 1.0);
    for u in -9..=3 {
        let top = top_of(u);
        for w in 6..=top {
            let seam = (u + 9) % 4 == 0;
            let colour = if elite && w == top && (-7..=1).contains(&u) {
                grain(STEEL[0], id, u, w)
            } else if elite && w >= top - 2 && (-7..=1).contains(&u) && refit_plate(id, u, w) {
                grain(PRIMER[1], id, u, w)
            } else if seam {
                // A seam, verdigris in it; a rivet every 4 on the Elite.
                if elite && w % 4 == 0 { grain(BRASS[0], id, u, w) } else { grain(VERDI[2], id, u, w) }
            } else if w == 6 {
                grain(OIL[0], id, u, w)
            } else if w >= top - 1 {
                grain(BRASS[1], id, u, w)
            } else {
                grain(BRASS[2 + (sh(id, u, w) * 1.7) as usize], id, u, w)
            };
            put(&mut pen, u, w + lift, colour);
        }
    }
    // Lamps: one at the carapace's front; the Elite's second at its back.
    put(&mut pen, 2, 9 + lift, f.light(1.0));
    put(&mut pen, 3, 9 + lift, f.light(1.0));
    if elite {
        put(&mut pen, -7, top_of(-7) - 2 + lift, f.light(0.9));
        put(&mut pen, -6, top_of(-6) - 2 + lift, f.light(0.9));
    }

    // The head: where its plate's middle is (body coords).
    let rest = (12.0f32, 2.0f32);
    let up = (8.0f32, 16.0f32);
    let down = (12.0f32, -1.0f32);
    let hb = if pose >= 0.0 { (rest.0 + (up.0 - rest.0) * reared, rest.1 + (up.1 - rest.1) * reared) } else { (rest.0 + (down.0 - rest.0) * slammed, rest.1 + (down.1 - rest.1) * slammed) };
    let (hu, hw) = (hb.0.round() as i32, hb.1.round() as i32);
    // The neck: three segments from the shoulder to the head's back,
    // bending up as it rears; vertebra plates over sinew.
    let shoulder = (3.0f32, 10.0 + lift as f32);
    let neck_end = (hu as f32 - 2.0, hw as f32 + 5.0);
    let ctrl = (shoulder.0 + 3.0 - 2.0 * reared, shoulder.1 + 3.0 + 5.0 * reared);
    let at = |s: f32| -> (i32, i32) {
        let (p, q, z) = ((1.0 - s) * (1.0 - s), 2.0 * (1.0 - s) * s, s * s);
        ((p * shoulder.0 + q * ctrl.0 + z * neck_end.0).round() as i32, (p * shoulder.1 + q * ctrl.1 + z * neck_end.1).round() as i32)
    };
    let joints = [at(0.0), at(0.36), at(0.7), at(1.0)];
    for s in 0..3 {
        let (a, b) = (joints[s], joints[s + 1]);
        pen.line(((a.0 * f.face as i32) + ju, a.1 + jw), ((b.0 * f.face as i32) + ju, b.1 + jw), |i, u, w| if i % 2 == 0 { grain(BRASS[2], id, u, w) } else { c3(OIL[1], 1.4) });
        pen.line(((a.0 * f.face as i32) + ju, a.1 + 1 + jw), ((b.0 * f.face as i32) + ju, b.1 + 1 + jw), |_, u, w| grain(BRASS[1 + (sh(id, u, w) * 2.0) as usize], id, u, w));
        // (Sinew under the plates: a neck three blocks thick, not a wire.)
        pen.line(((a.0 * f.face as i32) + ju, a.1 - 1 + jw), ((b.0 * f.face as i32) + ju, b.1 - 1 + jw), |i, _, _| if i % 3 == 1 { c3(VERDI[2], 0.8) } else { c3(OIL[1], 1.2) });
        put(&mut pen, b.0, b.1, if elite { c3(BRASS[0], 1.0) } else { c3(OIL[0], 1.5) });
    }
    // The anvil: a striking plate (STEEL on its face), a waist, a heavy top
    // with a horn to the front; VERDI in the recesses.
    // (A blocky reaction mass, grooved: never a goblet's outline.)
    let anvil = ["  ########   ", " ##########>>", " #vvvvvvvv#> ", " ##########  ", "  #vvvvvv#   ", " ==========  ", " ==========  "];
    for (row, line) in anvil.iter().enumerate() {
        for (c, ch) in line.bytes().enumerate() {
            if ch == b' ' {
                continue;
            }
            let (u, w) = (hu - 5 + c as i32, hw + 6 - row as i32);
            let colour = match ch {
                b'=' => grain(STEEL[1 + (sh(id, u, w) * 1.5) as usize], id, u, w),
                b'v' => grain(VERDI[1], id, u, w),
                b'>' => grain(BRASS[1], id, u, w),
                _ => {
                    if row == 0 { grain(BRASS[0], id, u, w) } else { grain(BRASS[1 + (sh(id, u, w) * 1.8) as usize], id, u, w) }
                }
            };
            put(&mut pen, u, w, colour);
        }
    }
    if elite {
        // The listening ear: a ribbed plate behind the head, on a sinew.
        let heard = rg.pts.get(RAYS + 1).is_some_and(|h| h.0 > 0.5);
        let blink = heard && rg.state == 2 && (0.3..0.9).contains(&since);
        for w in 0..6 {
            let u = hu - 7 - if w == 0 || w == 5 { 0 } else { 1 };
            put(&mut pen, u, hw + 1 + w, if w % 2 == 0 { grain(STEEL[1], id, u, w) } else { grain(BRASS[2], id, u, w) });
            put(&mut pen, u + 1, hw + 1 + w, c3(OIL[1], 1.3));
        }
        put(&mut pen, hu - 9, hw + 4, if blink { f.light(1.4) } else { f.light(0.5) });
        if blink {
            // The Heart answers with a pulse of its own light.
            crate::fx::emit(rg.goal.0, rg.goal.1, 12.0, [255.0, 120.0, 90.0], 1.6);
        }
    }
    if oc {
        // The infection: a knot sunk in the carapace, a vein down the seam at u = -5 to the belly
        // rim, and one along the crown's seams to the shoulder, up the neck's joints and onto the
        // anvil's striking plate (its working part).
        let k = (graft_c.0 as i32 - 1 + ju, graft_c.1 as i32 - 2 + lift + jw);
        let seam: [(i32, i32); 2] = [(-5 + ju, k.1), (-5 + ju, 7 + lift + jw)];
        let mut neck: Vec<(i32, i32)> = vec![(-1 + ju, k.1 + 1), (3 + ju, 10 + lift + jw)];
        for j in joints.iter().skip(1) {
            neck.push((j.0 + ju, j.1 + jw));
        }
        neck.push((hu - 3 + ju, hw + 1 + jw));
        draw_infection(&mut pen, f, &g, id, k, &[&seam, &neck], false);
    }
    drop(pen);

    // The slam: dust bursting out from under the plate; its wave.
    if rg.d > 0.0 {
        slam_and_wave(rg, f, v, pos, col);
    }
}

/// The slam's burst at the plate, and its wave's front running out along
/// the ground: the ground's own blocks jolting where it is, blocks leaping and
/// falling back behind it, a little dust (never a ring).
fn slam_and_wave(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let (a, d) = (rg.a as f64, rg.d as f64);
    let age = f.now - d;
    let dur = wave_s(a);
    if !(0.0..dur + 1.0).contains(&age) {
        return;
    }
    let s = rg.mark;
    let rr = (s.0 * s.0 + s.1 * s.1).sqrt().max(1.0);
    let sa = s.1.atan2(s.0);
    let up = (s.0 / rr, s.1 / rr);
    let along = (-up.1, up.0);
    let echo = a > 1000.0;
    let jolt = crate::tune::spectacle(dft_sim::spectacle::Part::DowserJolt);
    let key = (d.to_bits(), 0.0);
    let (slam, was) = {
        let mut m = FRONT.lock().unwrap();
        let e = m.entry(rg.id).or_insert(key);
        if e.0 != key.0 {
            *e = (key.0, 0.0);
            (true, 0.0)
        } else {
            (false, e.1)
        }
    };
    if slam {
        crate::fx::spark(s.0, s.1, 10, [255.0, 220.0, 160.0], 9.0);
        // (The camera jolted: harder for an echo.)
        crate::fx::flash_now(0.0, if echo { 6.0 } else { 2.5 * jolt.sqrt() as f32 });
    }
    // Dust out from under the plate either side, a little every frame for half a second.
    let dt = crate::cine::fluid_dt(0xD0E5_0000 ^ rg.id as u64, f.now) as f32;
    if age < 0.6 && dt > 0.0 {
        let fade = (1.0 - age / 0.6) as f32;
        for side in [-1.0, 1.0] {
            let p = (s.0 + along.0 * side * (3.0 + 6.0 * age) + up.0 * 0.5, s.1 + along.1 * side * (3.0 + 6.0 * age) + up.1 * 0.5);
            super::fracker::rig_dust(p.0, p.1, f.now, 1.5 + 2.0 * fade as f64, 1.5, 10.0 * dt * fade, 0.0, 10.0, 40.0);
        }
    }
    // Chips and grit bursting out from under the plate either side, in the struck ground's own
    // blocks, landing within the second.
    {
        let rgb = rg.pts.get(RAYS).map_or(0x786858u32, |p| p.1 as u32);
        let gc = [((rgb >> 16) & 255) as f32 / 255.0, ((rgb >> 8) & 255) as f32 / 255.0, (rgb & 255) as f32 / 255.0];
        let jolt_k = jolt.sqrt();
        for i in 0..14 {
            let h = |q: u64| crate::rnd::unit(rg.seed ^ d.to_bits(), i * 4 + q);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let vs = side * (4.0 + 9.0 * h(0)) * jolt_k;
            let vu = (5.0 + 7.0 * h(1)) * jolt_k;
            let tt = age - 0.04 * h(2);
            let z = vu * tt - 0.5 * 25.0 * tt * tt;
            if tt <= 0.0 || z <= 0.0 {
                continue;
            }
            let x = vs * tt + side * 3.0;
            let p = (s.0 + along.0 * x + up.0 * (0.5 + z), s.1 + along.1 * x + up.1 * (0.5 + z));
            let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(p.0, p.1), f.half, (sa - std::f64::consts::FRAC_PI_2) as f32);
            pen.block(0.0, 0.0, c3(gc, 0.6 + 0.5 * h(3) as f32));
        }
    }
    let front = a * (age / dur).min(1.0);
    if let Some(e) = FRONT.lock().unwrap().get_mut(&rg.id) {
        e.1 = front;
    }
    // The struck ground's colour (the sim's), for the jolted blocks.
    let rgb = rg.pts.get(RAYS).map_or(0x786858u32, |p| p.1 as u32);
    let gc = [((rgb >> 16) & 255) as f32 / 255.0, ((rgb >> 8) & 255) as f32 / 255.0, (rgb & 255) as f32 / 255.0];
    let speed = a / dur;
    for way in [-1.0f64, 1.0] {
        let th = way * std::f64::consts::FRAC_PI_2;
        let k = lobe(rg, th);
        let x = front * k;
        // A little dust each few metres the front passed since the last frame (small pours).
        let step = if echo { 24.0 } else { 8.0 };
        let mut m = ((was * k) / step).floor() + 1.0;
        while m * step <= x && m < 4000.0 {
            let ga = sa + way * m * step / rr;
            let p = (ga.cos() * (rr + 0.5), ga.sin() * (rr + 0.5));
            let fade = (1.0 - m * step / (a * k + 1.0)).max(0.2) as f32;
            super::fracker::rig_dust(p.0, p.1, f.now, 1.5 + 2.5 * fade as f64 * jolt.sqrt(), 1.0, 1.5 * fade * jolt.sqrt() as f32, 0.0, 8.0, 30.0);
            m += 1.0;
        }
        // Blocks of the ground leaping as the front passes and falling back, over the last
        // stretch it ran (a block every 2 m, each its own height; none at the real end).
        let hop_s = 0.9;
        let g_draw = 25.0;
        let spacing = if echo { 6.0 } else { 2.0 };
        let near = (x - speed * k * hop_s).max(3.0);
        let mut b = (near / spacing).ceil();
        while b * spacing <= x && jolt > 0.3 {
            let xb = b * spacing;
            // (Each its own moment and height, two in five not at all: in step they drew a neat
            // arc of dots over the ground, readable geometry.)
            let r = |q: i32| sh(rg.id ^ 0x1EA9 ^ (d.to_bits() as u32), b as i32 * 4 + q, way as i32) as f64;
            if r(0) < 0.4 {
                b += 1.0;
                continue;
            }
            let t = (x - xb) / (speed * k).max(1.0) - 0.3 * r(1);
            let hb = 1.8 * jolt * (0.2 + 1.6 * r(2) * r(2)) * (1.0 - xb / (a * k + 1.0)).max(0.3);
            let v0 = (2.0 * g_draw * hb).sqrt();
            let z = v0 * t - 0.5 * g_draw * t * t;
            if z > 0.0 {
                let ga = sa + way * xb / rr;
                let p = (ga.cos() * (rr + 0.5 + z), ga.sin() * (rr + 0.5 + z));
                let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(p.0, p.1), f.half, (ga - std::f64::consts::FRAC_PI_2) as f32);
                pen.block(0.0, 0.0, c3(gc, 0.8 + 0.3 * sh(rg.id, b as i32, 2)));
            }
            b += 1.0;
        }
        if age > dur {
            continue;
        }
        // The ground jolting where the front is now: its own colours, a run of 4-6 blocks lifted
        // (by the lever: a block today, three at the movie end), a dark gap under them.
        let lift = jolt.round() as i32;
        if lift <= 0 {
            continue;
        }
        let ga = sa + way * x / rr;
        let p = (ga.cos() * rr, ga.sin() * rr);
        let ang = (ga - std::f64::consts::FRAC_PI_2) as f32;
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(p.0, p.1), f.half, ang);
        let run = 4 + (sh(rg.id, (x / 3.0) as i32, 4) * 3.0) as i32;
        for i in 0..run {
            let u = (i - run / 2) as f32;
            let kk = 0.85 + 0.25 * sh(rg.id ^ 0x5EED, (x as i32) + i, 1);
            for h in 0..lift {
                pen.block(u, h as f32, c3(gc, kk * (1.0 - 0.06 * h as f32)));
            }
            pen.block(u, -1.0, c3(gc, 0.3));
        }
    }
}
