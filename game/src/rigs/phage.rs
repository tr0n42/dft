//! The phage, "the brood-back" (docs/art-direction/2026-12-28-unit-set/
//! direction.md, lottery units; the Surinam toad, its young out of pockets in
//! its back): a 54 x 28 hive, a squat warty dome of dark RUST hide over four
//! thick legs, its back pitted with brood pores in clusters, each its own size
//! (1 x 1 to 3 x 2), scattered as a Surinam toad's are (the art critic, 28
//! Dec: three even rows made a waffle), bone-rimmed; a low head at
//! the front with a cluster of swarm-colour eyes. It squats over its pit on
//! its legs, feet on the rim. Its brood (black with BRASS jaws, a step apart
//! from the swarm's own grey cutters) fountain out of the pores, swarm the
//! pit's face, and pour back in loaded; walking on, a stream of them carries
//! the load up to the mother swarm and comes back down into the pores. Its
//! pores are lit steadily while the brood is out (never blinking). Recalled,
//! it rises on its legs off the finished pit (the cinematic critic: the pit
//! was hidden under it) and walks on.
//!
//! The sim (dft-sim units/rig_phage.rs): states 1 settling, 2 digging,
//! 3 recalling, 4 walking; `a` the dig front's reach (m), `b` cells cut this
//! second; `mark` the pit's middle.

use super::*;
use crate::parts::{BRASS, OIL, RUST, STEEL, VERDI};

/// Half the hive's width, its belly's height over the ground standing, its
/// dome's height over the belly (blocks); pores on its back; its brood out.
const HALF: i32 = 27;
const BELLY: i32 = 8;
const DOME: f32 = 19.0;
const PORES: usize = 24;
const BROOD: usize = 44;

fn put(pen: &mut Pen, face: f32, u: i32, w: i32, c: [f32; 4]) {
    pen.block(u as f32 * face, w as f32, c);
}

/// The dome's top over the belly at u (blocks), lumpy.
fn top(id: u32, u: i32) -> i32 {
    let x = u as f32 / HALF as f32;
    let k = (1.0 - x * x).max(0.0).sqrt();
    // (Lumps: warts and brood swellings, a block or two, seeded.)
    let lump = (sh(id ^ 0xB0D, u / 3, 0) * 2.0).floor();
    (BELLY as f32 + 2.0 + DOME * k.powf(0.7) + lump * k) as i32
}

/// Its pores: (u, w of the lower-left, wide, high), in 4-5 seeded clusters over the dome's
/// upper part, each pore 1 x 1 to 3 x 2, scattered (never in rows), none touching another.
fn pores(id: u32) -> Vec<(i32, i32, i32, i32)> {
    let mut out: Vec<(i32, i32, i32, i32)> = Vec::with_capacity(PORES);
    let clusters = 4 + (sh(id, 1, 30) * 1.99) as i32;
    let mut tries = 0;
    while out.len() < PORES && tries < 400 {
        let k = tries % clusters;
        let cu = -20.0 + 40.0 * (k as f32 + 0.5) / clusters as f32 + (sh(id, k, 33) - 0.5) * 8.0;
        let cd = 4.0 + sh(id, k, 34) * 6.0;
        let (ru, rd) = (6.0 + sh(id, k, 35) * 3.0, 3.0 + sh(id, k, 36) * 2.0);
        let a = sh(id, tries, 37) * std::f32::consts::TAU;
        let rad = sh(id, tries, 38).sqrt();
        let u = (cu + a.cos() * ru * rad).round() as i32;
        let wide = 1 + (sh(id, tries, 39) * 2.99) as i32;
        let high = 1 + (sh(id, tries, 40) * 1.99) as i32;
        let w = top(id, u) - (cd + a.sin() * rd * rad).round() as i32 - high;
        tries += 1;
        if u.abs() > HALF - 5 || w < BELLY + 4 {
            continue;
        }
        if out.iter().any(|&(pu, pw, pwd, ph)| u < pu + pwd + 1 && pu < u + wide + 1 && w < pw + ph + 1 && pw < w + high + 1) {
            continue;
        }
        out.push((u, w, wide, high));
    }
    out
}

/// A brood cutter's way from its pore (on the hive's back) to the pit's face
/// (under it), `k` of the way: up out of the pore, out round the hive's
/// flank on the face's side, and down into the pit (a cubic curve).
fn round_side(p0: (f32, f32), p1: (f32, f32), k: f32) -> (f32, f32) {
    let side = if p1.0.abs() > 1.0 { p1.0.signum() } else if p0.0 >= 0.0 { 1.0 } else { -1.0 };
    let c1 = (side * (HALF as f32 + 12.0), p0.1 + 6.0);
    let c2 = (side * (HALF as f32 + 12.0), p1.1 + 2.0);
    let j = 1.0 - k;
    let (a, b, c, d) = (j * j * j, 3.0 * j * j * k, 3.0 * j * k * k, k * k * k);
    (a * p0.0 + b * c1.0 + c * c2.0 + d * p1.0, a * p0.1 + b * c1.1 + c * c2.1 + d * p1.1)
}

pub fn draw(rg: &RigView, f: &Frame, v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let face = f.face;
    let t = f.now as f32;
    let walking = rg.state == 4;
    let flying = rg.state == dft_sim::swarm::RIG_DESCEND || rg.state == dft_sim::swarm::RIG_LEAVE;
    let open = matches!(rg.state, 2 | 3);
    let since0 = (f.now - rg.since) as f32;
    // Squatting low while it settles, standing over the pit as it digs, rising off it on its
    // legs as the brood comes home (and staying up its first steps away).
    let rise = match rg.state {
        3 => (since0 / 1.5).clamp(0.0, 1.0),
        4 => (1.0 - (since0 - 1.5) / 1.5).clamp(0.0, 1.0),
        _ => 0.0,
    };
    let rise = (rise * rise * (3.0 - 2.0 * rise) * 8.0).round() as i32;
    let belly = if rg.state == 1 { BELLY - 2 } else { BELLY } + if flying { 6 } else { 0 } + rise;
    let sway = if walking { ((t * 1.6).sin() * 1.0).round() as i32 } else { 0 };
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);

    // Legs: four thick jointed legs, feet on the pit's rim (or stepping).
    for (k, (hip, foot)) in [(-17, -23), (-8, -19), (8, 19), (17, 23)].into_iter().enumerate() {
        let step = if walking { ((t * 2.2 + k as f32 * 1.7).sin() * 3.0) as i32 } else { 0 };
        let lift = if walking { (((t * 2.2 + k as f32 * 1.7).cos()).max(0.0) * 2.0) as i32 } else { 0 };
        let foot = (foot + step, lift + if flying { 4 } else { 0 });
        let hip = (hip, belly + 1);
        // The knee, out and up (biomech: no straight bar).
        let knee = ((hip.0 + foot.0) / 2 + (hip.0.signum()) * 4, (hip.1 + foot.1) / 2 + 3);
        for (a, b) in [(hip, knee), (knee, foot)] {
            for dw in 0..2 {
                pen.line(((a.0 as f32 * face) as i32, a.1 + dw), ((b.0 as f32 * face) as i32, b.1 + dw), |i, u, w| if (i + dw as usize) % 4 == 0 { grain(STEEL[2], id, u, w) } else if dw == 1 { grain(RUST[2], id, u, w) } else { grain(RUST[3], id, u, w) });
            }
        }
        // The foot: a splayed pad.
        for du in -1..=1 {
            put(&mut pen, face, foot.0 + du, foot.1, grain(RUST[3], id, foot.0 + du, 0));
        }
    }

    // The hide: a squat dome, dark RUST with warts, VERDI-slick in its folds,
    // ribbed underneath.
    // (Each course's seam rises and falls along it, a block or two: never ruled lines.)
    let course = |u: i32| (sh(id ^ 0xC05, u.div_euclid(7), 0) * 2.99) as i32 + ((u as f32 * 0.35).sin() * 1.2).round() as i32;
    for u in -HALF..=HALF {
        let tp = top(id, u) + sway + rise;
        let bot = belly + sway + if u.abs() > HALF - 4 { 2 + (u.abs() - (HALF - 4)) } else { 0 };
        for w in bot..=tp {
            let s = sh(id, u, w);
            let colour = if w == bot {
                // Ribs under the belly.
                if u % 3 == 0 { grain(RUST[2], id, u, w) } else { lin(0.08, 0.07, 0.07) }
            } else if w == tp {
                // Its crown, caked in the pit's dust.
                let d = 0.27 + 0.06 * s;
                lin(d * 1.05, d, d * 0.88)
            } else if (tp - w + course(u)).rem_euclid(6) == 0 && sh(id ^ 0x51, u / 4, w) < 0.7 {
                // The seams between its carapace courses, wandering (a little VERDI slick in them).
                if s < 0.12 { grain(VERDI[2], id, u, w) } else { c3(OIL[0], 1.2) }
            } else if (tp - w + course(u)).rem_euclid(6) == 1 {
                // Each course's lip, a step lighter.
                grain(RUST[1 + (s * 1.5) as usize], id, u, w)
            } else if sh(id ^ 0x3A, u / 2, w / 2) < 0.12 {
                // Warts.
                grain(RUST[1], id, u, w)
            } else {
                grain(RUST[2 + (s * 1.6) as usize], id, u, w)
            };
            put(&mut pen, face, u, w, colour);
        }
    }
    // The head: low at the front, a jaw under it, a cluster of eyes.
    for du in 0..9 {
        for w in belly - 1..belly + 8 {
            let u = HALF - 4 + du;
            let x = du as f32 - 3.0;
            let hw = (w - belly) as f32 - 3.0;
            if x * x / 30.0 + hw * hw / 20.0 > 1.0 {
                continue;
            }
            let c = if w == belly - 1 { grain(STEEL[2], id, u, w) } else if (u + w) % 4 == 0 { c3(OIL[0], 1.6) } else { grain(OIL[0], id, u, w) };
            put(&mut pen, face, u, w + sway, c);
        }
    }
    for (eu, ew, k) in [(HALF + 3, belly + 4, 1.0), (HALF + 4, belly + 2, 0.9), (HALF + 1, belly + 5, 0.8)] {
        put(&mut pen, face, eu, ew + sway, f.light(k));
    }

    // The pores: holes of their own sizes, bone rims, lit steadily inside while the brood is
    // out (each its own depth of light, never blinking).
    let ps = pores(id);
    for (i, &(pu, pw, pwd, ph)) in ps.iter().enumerate() {
        let pw = pw + sway + rise;
        let glow = 0.22 + 0.16 * sh(id, i as i32, 47);
        for du in -1..=pwd {
            for dw in -1..=ph {
                let inner = (0..pwd).contains(&du) && (0..ph).contains(&dw);
                let corner = (du == -1 || du == pwd) && (dw == -1 || dw == ph);
                if corner {
                    continue;
                }
                let colour = if inner {
                    if open { f.light(glow) } else { c3(OIL[1], 1.0) }
                } else if dw == ph && du >= 0 && du < pwd {
                    // The lip over it, bone; its sides and under it the hide swollen dark.
                    grain(STEEL[2], id, pu + du, pw + dw)
                } else if dw == -1 {
                    continue;
                } else {
                    grain(RUST[3], id, pu + du, pw + dw)
                };
                put(&mut pen, face, pu + du, pw + dw, colour);
            }
        }
    }
    drop(pen);

    // The brood: each on its own round (seeded, never in step): out of its
    // pore in an arc to a spot on the pit's face, a moment cutting there,
    // back in with its load.
    let reach = rg.a.max(2.0);
    let brood = |pen: &mut Pen, u: f32, w: f32, dirn: f32, loaded: bool| {
        // 3 x 2, black, its BRASS jaws a bright pair at the front, a lit eye.
        let s = if dirn >= 0.0 { 1.0 } else { -1.0 };
        pen.block(u - s, w, c3(OIL[0], 1.5));
        pen.block(u, w, c3(OIL[1], 1.3));
        pen.block(u - s, w + 1.0, c3(OIL[1], 1.2));
        pen.block(u, w + 1.0, c3(OIL[0], 1.8));
        pen.block(u + s, w + 1.0, c3(BRASS[0], 1.0));
        pen.block(u + s, w, c3(BRASS[1], 1.0));
        pen.block(u + 2.0 * s, w, c3(BRASS[0], 0.9));
        if loaded {
            pen.block(u, w - 1.0, c3([0.5, 0.43, 0.35], 1.0));
            pen.block(u - s, w - 1.0, c3([0.42, 0.36, 0.3], 1.0));
        }
    };
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
    let since = (f.now - rg.since) as f32;
    let mut at_face = 0usize;
    for i in 0..BROOD {
        let period = 2.2 + sh(id, i as i32, 41) * 1.6;
        let off = sh(id, i as i32, 42) * period;
        let (pu, pw, _, _) = ps[i % ps.len().max(1)];
        let (pu, pw) = (pu as f32 * face + 0.5, (pw + rise) as f32 + sway as f32 + 0.5);
        match rg.state {
            2 => {
                // (Out of the pores in turn over the first 2 s.)
                if since < sh(id, i as i32, 43) * 2.0 {
                    continue;
                }
                let tt = since + off;
                let round = (tt / period).floor() as i32;
                let ph = (tt / period).fract();
                // Its spot on the face this round: somewhere round the pit's
                // lower half, at the dig front.
                let th = std::f32::consts::PI * (1.05 + 0.9 * sh(id, i as i32, round));
                let (fu, fw) = (reach * th.cos(), reach * th.sin() + 1.0);
                let (u, w, d, loaded) = if ph < 0.3 {
                    let k = ph / 0.3;
                    { let (u, w) = round_side((pu, pw), (fu, fw), k); (u, w, fu - pu, false) }
                } else if ph < 0.65 {
                    at_face += 1;
                    let j = ((t * 7.0 + i as f32).sin() * 1.0).round();
                    (fu + j, fw, if j >= 0.0 { 1.0 } else { -1.0 }, false)
                } else {
                    let k = (ph - 0.65) / 0.35;
                    { let (u, w) = round_side((pu, pw), (fu, fw), 1.0 - k); (u, w, pu - fu, true) }
                };
                brood(&mut pen, u.round(), w.round(), d, loaded);
            }
            3 => {
                // Recalled: each pours back into its pore within 3 s.
                let k = (since / (1.0 + 2.0 * sh(id, i as i32, 44))).min(1.0);
                if k >= 1.0 {
                    continue;
                }
                let th = std::f32::consts::PI * (1.05 + 0.9 * sh(id, i as i32, 45));
                let (fu, fw) = (reach * th.cos(), reach * th.sin() + 1.0);
                let (u, w) = round_side((pu, pw), (fu, fw), 1.0 - k);
                brood(&mut pen, u.round(), w.round(), pu - fu, true);
            }
            _ => {}
        }
    }
    drop(pen);
    // Dust off the pit's face while the brood bites.
    if rg.state == 2 && rg.b > 0.0 && at_face > 0 {
        let th = std::f64::consts::PI * (1.1 + 0.8 * sh(id, (f.now * 0.7) as i32, 46) as f64);
        let (cx, cy) = f.world((reach as f64 * th.cos()) as f32, (reach as f64 * th.sin()) as f32 + 1.0);
        crate::smoke::wisp(cx, cy, f.now, (rg.b / 40.0).clamp(0.2, 0.8), if th.cos() > 0.0 { 1.0 } else { -1.0 }, 0.0);
    }
    // Walking on: the load goes up to the mother swarm in a loose stream of
    // brood, and they come back down into the pores.
    if walking {
        let up_s = 4.5;
        for i in 0..BROOD / 2 {
            let launch = sh(id, i as i32, 51) * 3.0;
            let s = since - launch;
            if !(0.0..2.0 * up_s).contains(&s) {
                continue;
            }
            let (pu, pw, _, _) = ps[i % ps.len().max(1)];
            let (bx, by) = f.world(pu as f32 * face, (pw + rise) as f32 + sway as f32);
            let top = rg.mother;
            let going_up = s < up_s;
            let k = if going_up { s / up_s } else { 1.0 - (s - up_s) / up_s };
            let k = (k * k * (3.0 - 2.0 * k)) as f64;
            let off = (sh(id, i as i32, 52) as f64 - 0.5) * 14.0 * (std::f64::consts::PI * k).sin();
            let (x, y) = (bx + (top.0 - bx) * k, by + (top.1 - by) * k);
            let rr = x.hypot(y).max(1.0);
            let (x, y) = (x - y / rr * off, y + x / rr * off);
            let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(x, y), f.half, f.angle + std::f32::consts::FRAC_PI_2);
            brood(&mut pen, 0.0, 0.0, if going_up { 1.0 } else { -1.0 }, going_up);
        }
    }
}
