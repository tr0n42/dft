//! The fracker, "the Lichtenberg squid" (docs/art-direction/2026-12-28-unit-
//! set/direction.md): a 20 x 12 burrower, an OIL blue-black mantle ribbed
//! like a squid's, a 6-block drill nose, a spool belly with its tentacles
//! coiled round it, yellow explosive stains streaking down from the ports.
//! It bores nose first (the sim throws the spoil), creeps its tentacles out
//! sideways through the ground, lit only by the explosive in them (the
//! fissure charge's light), backs up its bore and stands on emptied hose
//! stubs, walks clear of its field paying out a fuse hose, holds a beat with
//! every tentacle pulsing full and faster (the ground over them lifting a
//! block at the end), and fires: the fissure charge's own drawing runs the
//! detonation (game/src/fissure.rs, from the same shape:
//! `Fissures::sideways`), the sim heaves the ground over each tentacle, and
//! here a curtain of dust rises off each line as the detonation runs under it
//! (a little at a time, never one big pour: one filled the smoke's cells to a
//! flat slab; the art and cinematic critics, 28 Dec). A courier rope from the
//! mother swarm brings it new tentacles.
//!
//! Elite (the heavier nose cone): a bigger nose of hardened STEEL, the mantle
//! raised 2 with a lit STEEL lip, refit plates, BRASS collars on the stubs, a
//! second lamp. Overclocked (CREEP): the infection (VAT veins down the
//! mantle's ribs to the spool and the nose, a knot sunk in the mantle, heat
//! streaks); its fields go on slumping (the sim's), faintly lit along the old
//! tentacle lines, dust rising where each slow wave rolls.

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

/// Where the field's numbers sit in its points (dft-sim rig_fracker.rs: FRACK_COLOUR,
/// FRACK_GROUND).
const COLOUR: usize = 3;
const GROUND_AT: usize = 4;
/// The field's ground spans this many reaches across (dft-sim fissure.rs FISSURE_GROUND_SPAN).
const GROUND_SPAN: f64 = 2.4;

/// The field in its points (dft-sim units/rig_fracker.rs, `frack_numbers`):
/// its tentacles, built from the same numbers as the sim's.
fn shape(rg: &RigView) -> Option<std::rc::Rc<Fissures>> {
    const GROUND: usize = 4;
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
        // (Room for many fields on screen: cleared above 16, 17 fields in view recomputed
        // every one every frame; the performance critic, 28 Dec.)
        if m.len() > 96 {
            m.clear();
        }
        m.entry(seed ^ tip.0.to_bits().rotate_left(7) ^ tip.1.to_bits()).or_insert_with(|| std::rc::Rc::new(Fissures::sideways(tip, reach, seed, &ground, n, depth))).clone()
    }))
}

/// Dust (and a share `soot` of soot) put into the smoke's air at (x, y), game time `t`: `r` m
/// across, rising at `rise` m/s, `amount` as a pour's (`smoke_pour_k` an amount), living about
/// `life` s; its room a fine one `room` m either side, as a cutter's wisp's. (A pour asks for 700 m
/// of room: on the dev planet that merged with the flocks' far rooms into one grid of 8 m cells,
/// and the rigs' dust filled a few of them, a flat grey box with ruler-straight edges: the art and
/// cinematic critics' finding, 28 Dec, measured with DFT_SMOKEBOX.)
#[allow(clippy::too_many_arguments)]
pub(super) fn rig_dust(x: f64, y: f64, t: f64, rise: f64, r: f64, amount: f32, soot: f32, life: f64, room: f64) {
    if amount <= 0.0 {
        return;
    }
    let rr = x.hypot(y).max(1.0);
    let up = (x / rr, y / rr);
    let k = crate::tune::screen("smoke_pour_k", 0.004) as f32 * amount;
    crate::smoke::claim_wisps(x, y, room, t, 20.0);
    crate::smoke::source(crate::smoke::Source {
        fuel: 0.0,
        burn: 0.0,
        age0: (crate::smoke::life_s() - life.max(1.0)).max(0.0) as f32,
        at: (x, y),
        r: r.max(0.5),
        dust: k * (1.0 - soot),
        soot: k * soot,
        steam: 0.0,
        heat: 15.0 + 200.0 * soot,
        vel: ((up.0 * rise) as f32, (up.1 * rise) as f32),
        take: 0.3,
        size: 0.0,
    });
}

/// When in its held beat it fires (s after the beat began): at the sim's first step past the
/// lever's hold (the sim steps a rig once a second).
fn fire_s() -> f32 {
    let hold = crate::tune::spectacle(dft_sim::spectacle::Part::FrackerHold) as f32;
    (hold - 1e-4).ceil().max(1.0)
}

/// The ground's distance from the body's middle at angle `a`, as it was over the field when its
/// bore began (the sim's `fissure_ground`, in its points), and the ground's colour there.
fn surface(rg: &RigView, a: f64) -> Option<f64> {
    let p = &rg.pts;
    if p.len() < GROUND_AT + FISSURE_GROUND_N / 2 {
        return None;
    }
    let reach = p[1].0;
    let g = (rg.mark.0 * rg.mark.0 + rg.mark.1 * rg.mark.1).sqrt().max(1.0);
    let span = GROUND_SPAN * reach / g;
    let ma = rg.mark.1.atan2(rg.mark.0);
    let mut d = a - ma;
    d = d.sin().atan2(d.cos());
    let x = (d / span + 0.5) * (FISSURE_GROUND_N - 1) as f64;
    if !(0.0..=(FISSURE_GROUND_N - 1) as f64).contains(&x) {
        return None;
    }
    let at = |i: usize| -> f64 {
        let q = p[GROUND_AT + i / 2];
        if i % 2 == 0 { q.0 } else { q.1 }
    };
    let i = (x.floor() as usize).min(FISSURE_GROUND_N - 2);
    let k = x - i as f64;
    Some(at(i) * (1.0 - k) + at(i + 1) * k)
}

/// The field's top ground colour (sRGB 0-1).
fn ground_colour(rg: &RigView) -> [f32; 3] {
    let rgb = rg.pts.get(COLOUR).map_or(0x786858u32, |p| p.0 as u32);
    [((rgb >> 16) & 255) as f32 / 255.0, ((rgb >> 8) & 255) as f32 / 255.0, (rgb & 255) as f32 / 255.0]
}

/// The ground over the tentacles (and branches), a metre at a time along it: each metre's angle,
/// the ground's radius there, and when the detonation runs under it (s after it fires).
fn columns(rg: &RigView, sh_: &Fissures) -> Vec<(f64, f64, f64)> {
    let g0 = (rg.mark.0 * rg.mark.0 + rg.mark.1 * rg.mark.1).sqrt().max(1.0);
    let det = sh_.det_mps().max(1.0);
    let mut cols: std::collections::BTreeMap<i64, (f64, f64, f64)> = std::collections::BTreeMap::new();
    for (i, path) in sh_.paths.iter().enumerate() {
        if sh_.levels[i] >= 2 {
            continue;
        }
        for &(p, s) in path.iter() {
            let a = p.1.atan2(p.0);
            let Some(g) = surface(rg, a) else { continue };
            let deep = g - (p.0 * p.0 + p.1 * p.1).sqrt();
            if deep <= 0.0 {
                continue;
            }
            let key = (a * g0).round() as i64;
            let e = cols.entry(key).or_insert((deep, g, s / det));
            if deep < e.0 {
                *e = (deep, g, s / det);
            }
        }
    }
    cols.into_iter().map(|(k, (_, g, t))| (k as f64 / g0, g, t)).collect()
}

/// The ground over each tentacle a block up, a dark gap under it (the held beat's last moment).
fn lift_ground(rg: &RigView, f: &Frame, v: &View, sh_: &Fissures, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let gc = ground_colour(rg);
    for (a, g, _) in columns(rg, sh_) {
        let p = (a.cos() * (g + 0.5), a.sin() * (g + 0.5));
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(p.0, p.1), f.half, (a - std::f64::consts::FRAC_PI_2) as f32);
        pen.block(0.0, 0.0, c3(gc, 0.85 + 0.25 * sh(rg.id, (a * g) as i32, 3)));
        pen.block(0.0, -1.0, c3(gc, 0.25));
    }
}

/// The fuse hose: along the ground from the bore's mouth to the machine's spool, dark hose with
/// the explosive's light in its cracks; through the held beat a spark runs down it to the mouth.
fn fuse_hose(rg: &RigView, f: &Frame, v: &View, since: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let (m, p) = (rg.mark, (f.x, f.y));
    let (ma, pa) = (m.1.atan2(m.0), p.1.atan2(p.0));
    let (mr, pr) = ((m.0 * m.0 + m.1 * m.1).sqrt(), (p.0 * p.0 + p.1 * p.1).sqrt());
    let mut da = pa - ma;
    da = da.sin().atan2(da.cos());
    let len = (da.abs() * mr).max(1.0);
    let n = len.ceil() as i32;
    let spark = if rg.state == 6 { Some(1.0 - (since / fire_s()).clamp(0.0, 1.0)) } else { None };
    for i in 0..=n {
        let k = i as f64 / n as f64;
        let a = ma + da * k;
        // (Sagging into the ground's dips between: the field's ground where it is known.)
        let r = surface(rg, a).unwrap_or(mr + (pr - mr) * k) + 0.5;
        let q = (a.cos() * r, a.sin() * r);
        let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(q.0, q.1), f.half, (a - std::f64::consts::FRAC_PI_2) as f32);
        let lit = sh(rg.id ^ 0xF05E, i, 1) < 0.3;
        let c = if lit { lin(GEL_BACK[0] / 255.0 * 0.6, GEL_BACK[1] / 255.0 * 0.6, GEL_BACK[2] / 255.0 * 0.4) } else { c3(OIL[1], 1.2 + 0.2 * sh(rg.id, i, 2)) };
        pen.block(0.0, 0.0, c);
        if let Some(sk) = spark {
            if ((k as f32) - sk).abs() < 1.5 / n as f32 {
                pen.block(0.0, 0.0, lin(1.0, 0.86, 0.5));
                crate::fx::emit(q.0, q.1, 3.0, [255.0, 210.0, 120.0], 0.5);
            }
        }
    }
}

/// The curtains after it fires: off the ground over each tentacle as the detonation runs under
/// it, grit and gravel leaping in the ground's own blocks (each its own height, falling back) and
/// a little dust rising, every frame for a second or so (`FrackerCurtain` on the lever: how high,
/// how much, how long). The sim's heave follows a moment later (the ground's top thrown).
/// (The dust is kept small: on a busy body the smoke's cells are 8 m, the swarm's rooms spanning
/// over a kilometre, and much of it fills them to a flat box; the blocks carry the curtain.)
fn curtains(rg: &RigView, f: &Frame, v: &View, sh_: &Fissures, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let t = f.now - rg.d as f64;
    let k = crate::tune::spectacle(dft_sim::spectacle::Part::FrackerCurtain);
    let dur = 1.4 * k.powf(0.6);
    if !(0.0..dur + 3.0).contains(&t) {
        return;
    }
    let cols = columns(rg, sh_);
    // Grit leaping: a few blocks a metre, up to `fracker_curtain_m` (6 m today) times the lever's
    // square root, falling at the rigs' pull (on the lever too: RigFall).
    {
        let gc = ground_colour(rg);
        let high = crate::tune::screen("fracker_curtain_m", 6.0) * k.sqrt();
        let g = (9.8 * crate::tune::spectacle(dft_sim::spectacle::Part::RigFall)).max(2.0);
        let n = (2.0 + k).round() as usize;
        for (j, &(a, gr, t0)) in cols.iter().enumerate() {
            let up = (a.cos(), a.sin());
            let side = (-up.1, up.0);
            for b in 0..n {
                let h = |q: u64| crate::rnd::unit(rg.seed ^ 0xC47A ^ rg.d.to_bits() as u64, (j * 8 + b) as u64 * 4 + q);
                let age = t - t0 - 0.08 * b as f64;
                let hb = high * (0.25 + 0.95 * h(0));
                let v0 = (2.0 * g * hb).sqrt();
                let z = v0 * age - 0.5 * g * age * age;
                if age <= 0.0 || z <= 0.0 || age > 4.0 {
                    continue;
                }
                let x = (h(1) - 0.5) * 6.0 * age;
                let p = (up.0 * (gr + 0.5 + z) + side.0 * x, up.1 * (gr + 0.5 + z) + side.1 * x);
                let mut pen = Pen::new(&mut *pos, &mut *col, v.to_screen(p.0, p.1), f.half, (a - std::f64::consts::FRAC_PI_2) as f32);
                pen.block(0.0, 0.0, c3(gc, 0.55 + 0.45 * h(2) as f32));
            }
        }
    }
    let dt = crate::cine::fluid_dt(0xF2AC_C000 ^ rg.id as u64, f.now) as f32;
    if dt <= 0.0 || t > dur + 1.2 {
        return;
    }
    for (j, &(a, g, t0)) in cols.iter().enumerate() {
        let age = t - t0;
        if !(0.0..dur).contains(&age) || j % 2 == 1 {
            continue;
        }
        let fade = (1.0 - age / dur) as f32;
        let p = (a.cos() * (g + 0.5), a.sin() * (g + 0.5));
        let rise = (3.0 + 3.0 * sh(rg.id ^ 0xC0E7, j as i32, 1) as f64) * k.sqrt();
        rig_dust(p.0, p.1, f.now, rise, 1.2, 2.0 * k as f32 * dt * fade, 0.05, 12.0 * k.sqrt(), 60.0);
    }
    // The detonation's gas up the open bore: a dark breath out of its mouth.
    if t < 1.2 {
        let m = rg.mark;
        rig_dust(m.0, m.1, f.now, 6.0, 1.5, 3.0 * dt * (1.0 - t / 1.2) as f32, 0.3, 8.0, 60.0);
    }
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
        5 | 6 | 8 => 1.0,
        _ => 0.0,
    };
    // (Reloaded by the rope in its last seconds after the blast.)
    let empty = matches!(rg.state, 5 | 6 | 8) || (rg.state == 4 && crept > 0.15) || (rg.state == 7 && since < 6.5);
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
    if let Some(sh) = shape(rg).filter(|_| matches!(rg.state, 4..=6 | 8)) {
        tentacles(rg, f, v, &sh, crept, since, pos, col);
        // The held beat's end: the ground over each tentacle lifting a block just before it fires.
        if rg.state == 6 {
            let fire = fire_s();
            if (fire - 0.35..fire + 0.2).contains(&since) {
                lift_ground(rg, f, v, &sh, pos, col);
            }
        }
    }
    // The fuse hose from the bore's mouth to where it stands, clear of the field; the spark
    // running down it through the held beat.
    if matches!(rg.state, 8 | 6) {
        fuse_hose(rg, f, v, since, pos, col);
    }
    // After it fires: the dust curtains along each tentacle line.
    if rg.state == 7 {
        if let Some(sh) = shape(rg) {
            curtains(rg, f, v, &sh, pos, col);
        }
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
    for u in -10..=3 {
        let (lo, top) = (bottom_of(u), top_of(u));
        for w in lo..=top {
            let rib = (u + 10) % 3 == 0;
            let colour = if elite && w == top && (-7..=2).contains(&u) {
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
        let swing = if matches!(rg.state, 2 | 8) { ((t * 4.0 + k as f32 * 1.7).sin() * 1.5).round() as i32 } else { 0 };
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
        // The infection: a knot sunk in the mantle behind its crown, veins down the rib at
        // u = -4 to the spool's drum and along the belly to the drill nose's root.
        let k = (graft_c.0 as i32 - 1, graft_c.1 as i32 - 2);
        let spool: [(i32, i32); 2] = [(-4, k.1), (-4, 4)];
        let nose: [(i32, i32); 3] = [(-1, k.1 - 1), (-1, 6), (5, 6)];
        // (In its pen's own frame: the hull's coordinates moved as `put` moves them.)
        let mv = |p: (i32, i32)| if below { (p.0 - nose_tip + depth.round() as i32, p.1 - 6 + jw) } else { (p.0 + ju, p.1 + lift + jw) };
        let spool: Vec<(i32, i32)> = spool.iter().map(|&p| mv(p)).collect();
        let nose: Vec<(i32, i32)> = nose.iter().map(|&p| mv(p)).collect();
        if below {
            let fb = Frame { face: 1.0, angle: f.angle - std::f32::consts::FRAC_PI_2, ..f.clone_for() };
            draw_infection(&mut pen, &fb, &g, id, mv(k), &[&spool, &nose], false);
        } else {
            draw_infection(&mut pen, f, &g, id, mv(k), &[&spool, &nose], false);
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
    // (Full, a pulse quickening to the moment it fires, swelling as it does.)
    let k = (since / fire_s()).clamp(0.0, 1.0);
    let pulse = if full { 1.0 + (0.25 + 0.4 * k) * (since * (10.0 + 22.0 * since)).sin().abs() } else if matches!(rg.state, 5 | 8) { 1.0 } else { 0.8 };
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
                // (Not by the root, where every tentacle starts and their lights stacked to white;
                // the art critic's no-white rule.)
                if crack && lit % 4 == 0 && s - s0 > 4.0 {
                    crate::fx::emit(p.0, p.1, if thick { 3.5 } else { 2.2 }, c, 0.4 * glow.min(1.3) * if thick { 1.0 } else { 0.6 });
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
    const FROM: usize = GROUND_AT + FISSURE_GROUND_N / 2;
    if rg.pts.len() < FROM + 3 {
        return;
    }
    if matches!(rg.state, 7 | 2) {
        if let Some(sh_) = shape(rg) {
            // (Away from the root, where every line starts and the lights stacked to white, and a
            // few: every 6 m of the main lines, at 0.3.)
            let mut n = 0;
            for (i, path) in sh_.paths.iter().enumerate() {
                if sh_.levels[i] >= 1 {
                    continue;
                }
                let mut s = path[0].1 + 6.0;
                let end = path[path.len() - 1].1;
                let mut k = 0;
                while s <= end && n < 24 {
                    if let Some(p) = at_s(path, s) {
                        let fl = 0.5 + 0.5 * ((f.now * 1.3 + k as f64 * 0.7).sin() * (f.now * 3.1 + k as f64 * 1.9).sin()).abs() as f32;
                        // (Every 6 m at 0.3: every 3 m at 0.7 the overlaps lit the rock pure white;
                        // the art critic, 28 Dec.)
                        crate::fx::emit(p.0, p.1, 5.0, [150.0, 235.0, 190.0], 0.3 * fl);
                        n += 1;
                    }
                    s += 6.0;
                    k += 1;
                }
            }
        }
    }
    let mut i = FROM;
    while i + 3 <= rg.pts.len() {
        let (c, (_, _), (front, last)) = (rg.pts[i], rg.pts[i + 1], rg.pts[i + 2]);
        // (A wave's dust a little every frame for 1.5 s, at a few places along its slumping
        // front: sixteen pours at once filled the smoke's cells to a flat box; the art critic.)
        let age = f.now - last;
        if (0.0..1.5).contains(&age) && last > 0.0 {
            let dt = crate::cine::fluid_dt(0xF2AC_0000 ^ ((rg.id as u64) << 8) ^ i as u64, f.now) as f32;
            let ca = c.1.atan2(c.0);
            let rr = (c.0 * c.0 + c.1 * c.1).sqrt().max(1.0);
            let fade = (1.0 - age / 1.5) as f32;
            for way in [-1.0, 1.0] {
                for j in 0..3 {
                    let x = front - 4.0 * j as f64 - 2.0 * age;
                    let a = ca + way * x / rr;
                    let p = (a.cos() * (rr + 0.5), a.sin() * (rr + 0.5));
                    rig_dust(p.0, p.1, f.now, 2.5 + 2.0 * fade as f64, 1.5, 6.0 * dt * fade, 0.0, 14.0, 40.0);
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
