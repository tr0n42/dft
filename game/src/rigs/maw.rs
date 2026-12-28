//! The maw, "the Terrace-eater" (docs/art-direction/2026-12-28-unit-set/
//! direction.md): 200 x 70 blocks, a bulldozer-millipede. A long carapace of
//! overlapping arched tergites (PRIMER and RUST, the set's heaviest grime: a
//! caked dust band along its underside, dust on every top), dozens of short
//! sinew legs stepping in metachronal waves, a massive head with a slit of
//! swarm-colour eyes, and in front the jaw-blade: overlapping tooth plates
//! down to the floor it scrapes, their edges worn to bare STEEL. Rubble rides
//! a conveyor along its spine to a segmented spreader boom at its back, which
//! spills it (the sim's thrown spoil falls from its tip).
//!
//! Elite: the carapace raised 3 over its front 60% with a lit STEEL lip,
//! refit plates, BRASS collars, a second lamp group at the boom's root, and
//! the fix shown: ripper tines under the blade for the deeper layer; the
//! legs step steadier.
//! Overclocked (GORGE): the graft sunk into its back, TEMPER round it, a
//! filament to the second blade, which reaches ahead under the first, through
//! the rock, to the lower floor; surges and stalls.

use super::*;
use crate::parts::{BRASS, OIL, PRIMER, RUST, STEEL, TEMPER};

fn put(pen: &mut Pen, f: &Frame, u: i32, w: i32, c: [f32; 4]) {
    pen.block(u as f32 * f.face, w as f32, c);
}

/// Dust caked on it: the ground's own near-grey browns.
fn dust(id: u32, u: i32, w: i32, k: f32) -> [f32; 4] {
    let d = (0.30 + 0.09 * sh(id ^ 0xD057, u, w)) * k;
    lin(d * 1.06, d, d * 0.86)
}

/// Rubble on the conveyor and in the blade: rock colours, near-grey browns
/// and greys with a few rust-red pieces.
fn rubble(id: u32, n: i32) -> [f32; 4] {
    let s = sh(id ^ 0x2B, n, 3);
    if s < 0.2 {
        grain(RUST[1], id, n, 1)
    } else {
        let d = 0.38 + 0.24 * sh(id ^ 0x2C, n, 5);
        lin(d * 1.04, d * 0.99, d * 0.92)
    }
}

/// Its carapace: tergites from its back (u -84) to its head (u 68), each
/// 11-17 blocks long (seeded), arched high toward its front and tucked low at
/// its back under the one behind (shingles laid the way it pushes), the line
/// of them humped highest a little ahead of its middle.
struct Hull {
    /// Each tergite's first u, its length and its arch's height.
    terg: Vec<(i32, i32, f32)>,
    elite: bool,
}

impl Hull {
    fn new(id: u32, elite: bool) -> Hull {
        let mut terg = Vec::new();
        let mut u = -84;
        let mut i = 0;
        while u < 68 {
            let l = 11 + (sh(id ^ 0x7E6, i, 1) * 7.0) as i32;
            let l = l.min(68 - u).max(4);
            terg.push((u, l, 2.0 + 3.0 * sh(id ^ 0x7E6, i, 2)));
            u += l;
            i += 1;
        }
        Hull { terg, elite }
    }

    /// The tergite `u` is in: (its index, u from its start, its length, its arch).
    fn at(&self, u: i32) -> (usize, i32, i32, f32) {
        for (i, &(s, l, h)) in self.terg.iter().enumerate() {
            if u < s + l {
                return (i, (u - s).max(0), l, h);
            }
        }
        let (s, l, h) = *self.terg.last().unwrap();
        (self.terg.len() - 1, (u - s).min(l - 1), l, h)
    }

    fn top(&self, u: i32) -> i32 {
        let k = ((u + 84) as f32 / 152.0).clamp(0.0, 1.0);
        // (The hump: low at the back, highest at 0.75 of the way, easing at the head.)
        let hump = 1.0 - ((k - 0.75) / 0.75).powi(2);
        let base = 22.0 + 18.0 * hump.max(0.0);
        let (_, x, l, h) = self.at(u);
        let peak = l as f32 * 0.65;
        let arch = h - (x as f32 - peak).powi(2) / (l as f32 * 1.2);
        let raise = if self.elite && u >= -28 { 3.0 } else { 0.0 };
        (base + arch.max(-1.5) + raise).round() as i32
    }
}

pub fn draw(rg: &RigView, f: &Frame, _v: &View, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) {
    let id = rg.id;
    let elite = rg.tier != Tier::Normal;
    let oc = rg.tier == Tier::Overclocked;
    let g = graft_state(rg, f.now);
    let flying = rg.state == dft_sim::swarm::RIG_DESCEND || rg.state == dft_sim::swarm::RIG_LEAVE;
    let pushing = rg.state == 1;
    let reversing = rg.state == 2;
    let starved = rg.state == 3;
    let t = f.now as f32;
    let (ju, jw) = (g.shudder.0 as i32, g.shudder.1 as i32);
    // How fast it goes (its legs and conveyor): the sim's pace.
    let pace = if starved || g.shudder != (0.0, 0.0) && rg.mood == 2 {
        0.0
    } else if g.surging {
        2.2
    } else if reversing {
        2.0
    } else if elite {
        1.25
    } else {
        1.0
    };
    // The ground under it, in its own frame (u along its front, w up), from
    // the sim's samples; and the floor its blade scrapes.
    let (sa, ca) = (f.angle as f64).sin_cos();
    let to_body = |p: (f64, f64)| -> (f32, f32) {
        let (dx, dy) = (p.0 - f.x, p.1 - f.y);
        (((dx * ca + dy * sa) as f32) * f.face, (-dx * sa + dy * ca) as f32)
    };
    let mut ground: Vec<(f32, f32)> = if rg.pts.len() >= 22 && !flying { rg.pts[..21].iter().map(|&p| to_body(p)).collect() } else { Vec::new() };
    ground.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ground_w = |u: f32| -> f32 {
        if ground.len() < 2 {
            return if flying { -8.0 } else { 0.0 };
        }
        if u <= ground[0].0 {
            return ground[0].1;
        }
        for w in ground.windows(2) {
            if u <= w[1].0 {
                let k = (u - w[0].0) / (w[1].0 - w[0].0).max(1e-3);
                return w[0].1 + (w[1].1 - w[0].1) * k;
            }
        }
        ground[ground.len() - 1].1
    };
    // Its body drapes over the ground like a millipede's over steps: each
    // column rides on the ground under it, smoothed over 50 m.
    let drape: Vec<i32> = (-112..=112)
        .map(|u| {
            if flying || ground.len() < 2 {
                return 0;
            }
            let uc = (u as f32).clamp(-84.0, 70.0);
            let mut sum = 0.0;
            for k in -5..=5 {
                sum += ground_w(uc + k as f32 * 5.0);
            }
            (sum / 11.0).round() as i32
        })
        .collect();
    let dr = |u: i32| drape[(u.clamp(-112, 112) + 112) as usize];
    let floor = if flying { 0.0 } else { -(rg.a.round()) };
    let layer = rg.d.max(1.0);
    let lift = if flying { 4 } else { 0 };
    let belly = 6 + lift;
    let hull = Hull::new(id, elite);
    let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);

    // The graft (GORGE) sunk into the back at u 24-31, its TEMPER round it.
    let graft_at = (22, hull.top(28) - 5);
    let gc = (graft_at.0 as f32 + 6.0, graft_at.1 as f32 + 6.0);
    let temper = |u: i32, w: i32| -> Option<[f32; 4]> {
        if !oc {
            return None;
        }
        let d = ((u as f32 - gc.0).powi(2) + (w as f32 - gc.1).powi(2)).sqrt();
        temper_at(d, g.bloom * 1.6, id, u, w).map(|c| grain(c, id, u, w))
    };

    // ---- Legs: dozens, short, in metachronal waves (back to front). ----
    let amp = if elite { 1.0 } else { 1.6 };
    for (k, lu) in (-82..=66).step_by(5).enumerate() {
        let lu = lu + (sh(id, k as i32, 11) * 2.0) as i32;
        let ph = t * 2.4 * pace - k as f32 * 0.55;
        let swing = ph.rem_euclid(std::f32::consts::TAU) < 2.2 && pace > 0.0;
        let off = (ph.sin() * amp * pace.min(1.5)).round() as i32;
        let top = belly + dr(lu);
        let gw = ground_w(lu as f32).round() as i32;
        let foot = if flying { top - 3 } else { gw.min(top - 2) + if swing { 1 } else { 0 } };
        // Thigh down from the belly (2 wide), then the shin to the foot, set
        // back by the wave.
        for w in foot..top {
            let knee = w > top - 3;
            let uu = if knee { lu } else { lu + off };
            let c = if elite && w == top - 3 { c3(BRASS[1], 1.0) } else if knee { grain(RUST[2], id, uu, w) } else { grain(RUST[3], id ^ 3, uu, w) };
            put(&mut pen, f, uu + ju, w + jw, c);
            put(&mut pen, f, uu + 1 + ju, w + jw, if knee { grain(RUST[3], id, uu, w) } else { lin(0.1, 0.08, 0.08) });
        }
        // The foot: a three-block hoof, dust-caked.
        for du in -1..2 {
            put(&mut pen, f, lu + off + du + ju, foot + jw, dust(id, lu + du, foot, 1.0));
        }
    }

    // ---- The hull: tergites from the back (u -84) to the head (u 68). ----
    for u in -84..68 {
        let o = dr(u) + lift + jw;
        let top = hull.top(u);
        let (ti, x, tl, _) = hull.at(u);
        let b0 = belly - lift;
        // (Dust heaped 1-3 deep on top; each tergite weathered its own way:
        // how far its PRIMER reaches before the RUST shows.)
        let dust_n = 1 + (sh(id ^ 0xD1, u / 3, 0) * 2.5) as i32;
        let primer_n = 3 + (sh(id ^ 0xA7, ti as i32, 0) * 9.0) as i32;
        let ridge = b0 + 17;
        for w in b0..=top {
            let from_top = top - w;
            let colour = if let Some(c) = temper(u, w) {
                c
            } else if from_top == 0 && elite && u >= -28 {
                // The Elite's lit lip along the raised armour.
                grain(STEEL[0], id, u, w)
            } else if from_top < dust_n {
                // Caked with the ground it scrapes.
                dust(id, u, w, 1.1)
            } else if from_top == dust_n && sh(id ^ 0xD2, u, 0) < 0.6 {
                // The light catching the plate's edge.
                grain(PRIMER[0], id, u, w)
            } else if w < b0 + 2 {
                // The sinew under the carapace, wet.
                lin(0.1, 0.07, 0.07)
            } else if w < b0 + 8 {
                // The grime band: caked dust over rust, the heaviest in the set.
                if sh(id ^ 0x6A, u / 2, w) < 0.72 { dust(id, u, w, 0.8 + 0.1 * (w - b0) as f32 / 8.0) } else { grain(RUST[3], id, u, w) }
            } else if x == 0 {
                // The tuck under the tergite behind: OIL in the gap.
                c3(OIL[0], 1.4)
            } else if w == ridge {
                // The keel line along its flank, catching the light.
                grain(RUST[0], id, u, w)
            } else if w == ridge - 1 {
                grain(RUST[3], id, u, w)
            } else if x == 1 && elite && w % 4 == 0 {
                // A rivet every 4 along the refit seams.
                grain(BRASS[1], id, u, w)
            } else if elite && refit_plate(id, u, w) {
                grain(PRIMER[1], id, u, w)
            } else {
                // PRIMER over the upper carapace, RUST below; rust streaks
                // running down from the edge; grime splashed up the flank.
                let streak = sh(id ^ 0x51, u, 0) < 0.14 && from_top > 3;
                let splash = w < b0 + 12 && sh(id ^ 0x52, u, w) < 0.35;
                if splash {
                    dust(id, u, w, 0.85)
                } else if streak {
                    grain(RUST[1], id, u, w)
                } else if from_top < primer_n {
                    grain(PRIMER[(1 + (sh(id, u, w / 2) * 2.4) as usize).min(3)], id, u, w)
                } else {
                    grain(RUST[(1 + (sh(id, u / 2, w / 3) * 2.6) as usize).min(3)], id, u, w)
                }
            };
            put(&mut pen, f, u + ju, w + o, colour);
        }
        // A spiracle in each tergite's flank: a dark pore with a sinew lip.
        if x == tl / 2 || x == tl / 2 + 1 {
            let pw = b0 + 12;
            for dw in 0..3 {
                put(&mut pen, f, u + ju, pw + dw + o, if dw == 1 { lin(0.04, 0.03, 0.03) } else { lin(0.2, 0.08, 0.07) });
            }
        }
        // The tendon along the lower flank, sagging between tergites.
        let sag = x.min(tl - x) / 3;
        put(&mut pen, f, u + ju, b0 + 9 - sag + o, lin(0.24, 0.09, 0.08));
    }

    // ---- The head: a massive carapace over the blade's roots, u 66-90,
    // domed at the back and sloping to a brow over the blade. ----
    let ho = dr(78) + lift + jw;
    let b0 = belly - lift;
    let head_top = hull.top(65) + dr(65) - dr(78);
    let head_w = |u: i32| -> i32 {
        let x = (u - 66) as f32;
        (head_top as f32 + 10.0 - (x - 4.0).max(0.0).powi(2) / 18.0).round() as i32
    };
    for u in 66..91 {
        let top = head_w(u);
        for w in b0..=top {
            let from_top = top - w;
            let colour = if let Some(c) = temper(u, w) {
                c
            } else if from_top <= 1 {
                dust(id, u, w, 1.1)
            } else if elite && from_top == 2 {
                grain(STEEL[0], id, u, w)
            } else if from_top == 2 {
                grain(PRIMER[0], id, u, w)
            } else if w < b0 + 8 {
                if sh(id ^ 0x6A, u / 2, w) < 0.72 { dust(id, u, w, 0.85) } else { grain(RUST[3], id, u, w) }
            } else if u == 66 || u == 77 {
                // Its plates' seams.
                c3(OIL[0], 1.3)
            } else if u >= 86 {
                // The brow's underside, in shadow.
                grain(RUST[3], id, u, w)
            } else if elite && refit_plate(id, u, w) {
                grain(PRIMER[1], id, u, w)
            } else {
                grain(PRIMER[(1 + (sh(id, u, w / 2) * 2.2) as usize).min(3)], id, u, w)
            };
            put(&mut pen, f, u + ju, w + ho, colour);
        }
    }
    // The eyes: a ragged cluster of swarm-colour slits on the brow, none in a row.
    let brow = head_w(86) - 5;
    for (du, dw) in [(0, 0), (1, 0), (3, 2), (4, 2), (2, -3), (-2, -1)] {
        put(&mut pen, f, 84 + du + ju, brow + dw + ho, f.light(1.0));
    }
    if elite {
        // The second lamp group, at the boom's root.
        for u in [-78, -77, -75] {
            put(&mut pen, f, u + ju, hull.top(u) - 3 + dr(u) + lift + jw, f.light(0.9));
        }
    }

    // ---- The jaw-blade: a curved moldboard of overlapping tooth plates from
    // under the brow down to the floor (raised while it reverses), worn to
    // STEEL where it bites. In the ground's frame from here (its foot on the
    // floor). ----
    let blade_top = b0 + 28 + ho;
    let foot = if pushing || starved { floor as i32 } else { ground_w(98.0).round() as i32 + 3 };
    let foot = foot.min(blade_top - 12);
    let rows = (blade_top - foot).max(6);
    // Its front line: the top lip curled forward, the middle set back, the foot forward.
    let front = |w: i32| -> i32 {
        let k = (blade_top - w) as f32 / rows as f32;
        (96.0 + 5.0 * (2.0 * k - 1.0).powi(2) + 2.0 * k).round() as i32
    };
    for w in foot..=blade_top {
        let band = (blade_top - w) / 6;
        let in_band = (blade_top - w) % 6;
        // (Each plate's lower edge laps a block over the plate below.)
        let fu = front(w) + if in_band == 5 { 1 } else { 0 };
        for u in fu - 11..=fu {
            let colour = if let Some(c) = temper(u, w - ho) {
                c
            } else if u == fu || w == foot {
                // Worn bright where it bites.
                grain(STEEL[if w == foot || in_band == 5 { 0 } else { 1 }], id, u, w)
            } else if in_band == 5 && u >= fu - 3 {
                grain(STEEL[2], id, u, w)
            } else if in_band == 5 {
                grain(RUST[3], id, u, w)
            } else if u <= fu - 10 {
                c3(OIL[0], 1.5)
            } else if elite && refit_plate(id, u, w) {
                grain(PRIMER[1], id, u, w)
            } else if sh(id ^ 0xB1, u, band) < 0.25 {
                dust(id, u, w, 0.9)
            } else {
                grain(RUST[(1 + (sh(id, u / 2, w) * 2.0) as usize).min(3)], id, u, w)
            };
            put(&mut pen, f, u + ju, w + jw, colour);
        }
    }
    let edge_u = front(foot) - 2;
    // The teeth along the cutting edge: STEEL, TEMPER straw at the tips.
    for k in 0..5 {
        let u = front(foot) - 8 + k * 2;
        put(&mut pen, f, u + ju, foot - 1 + jw, c3(if k == 4 { TEMPER[0] } else { STEEL[0] }, 1.0));
    }
    put(&mut pen, f, front(foot) + 1 + ju, foot + jw, c3(TEMPER[0], 1.0));
    if elite {
        // The fix: ripper tines under the blade, for the deeper layer.
        for (k, du) in [-7, -3, 1].into_iter().enumerate() {
            let len = 4 + (k as i32 % 2);
            for w in foot - len..foot {
                put(&mut pen, f, edge_u + du + ju, w + jw, grain(STEEL[if w == foot - len { 0 } else { 1 }], id, du, w));
            }
            put(&mut pen, f, edge_u + du + ju, foot + jw, c3(BRASS[1], 1.0));
        }
    }
    // The blade's arms: sinew rams from the head to the moldboard's back.
    for (k, (hu, hw)) in [(84, b0 + 3), (80, b0 + 14)].into_iter().enumerate() {
        let a = (hu, hw + ho);
        let bw = foot + rows * (1 + k as i32) / 3;
        let b = (front(bw) - 11, bw);
        for d in 0..2 {
            pen.line((((a.0) as f32 * f.face) as i32 + ju, a.1 + d + jw), (((b.0) as f32 * f.face) as i32 + ju, b.1 + d + jw), |i, _, _| if i % 4 == 0 { grain(STEEL[1], id, i as i32, d) } else { lin(0.16, 0.08, 0.08) });
        }
    }
    // The windrow it pushes: a boil of rubble at the blade's foot, climbing
    // its face to the conveyor while it cuts.
    if pushing && rg.b > 0.0 {
        let n = (rg.b as i32).clamp(4, 24);
        for i in 0..n {
            let s = sh(id, i, 31);
            let ph = (t * 0.9 * pace + s * 7.0).rem_euclid(1.0);
            let uu = edge_u + 3 + (s * 5.0) as i32 - (ph * 4.0) as i32;
            let ww = foot + (ph * (rows as f32 + 2.0)) as i32;
            put(&mut pen, f, uu + ju, ww + jw, rubble(id, i + (t * 2.0) as i32));
        }
        for i in 0..10 {
            let s = sh(id, i, 33);
            put(&mut pen, f, edge_u + 3 + (s * 6.0) as i32 + ju, foot + (sh(id, i, 34) * 2.0) as i32 + jw, rubble(id, i));
        }
    }

    // ---- The spreader boom: a segmented arm from the back, rising behind. ----
    let bo = dr(-80) + lift + jw;
    let root = (-80, hull.top(-80) - 2);
    let tip = (-100, 56);
    let segs = 9;
    let mut joints = Vec::new();
    for i in 0..=segs {
        let k = i as f32 / segs as f32;
        // (A slight droop and sway: tendon, not a bar.)
        let sway = if i > 0 { ((t * 0.7 + i as f32 * 0.9).sin() * 0.6 * k * if elite { 0.6 } else { 1.0 }).round() as i32 } else { 0 };
        let u = root.0 as f32 + (tip.0 - root.0) as f32 * k;
        let w = root.1 as f32 + (tip.1 - root.1) as f32 * k - 8.0 * k * (1.0 - k);
        joints.push((u.round() as i32 + sway, w.round() as i32 + bo));
    }
    for i in 0..segs {
        let (a, b) = (joints[i], joints[i + 1]);
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs())).max(1);
        for j in 0..=n {
            let k = j as f32 / n as f32;
            let u = (a.0 as f32 + (b.0 - a.0) as f32 * k).round() as i32;
            let w = (a.1 as f32 + (b.1 - a.1) as f32 * k).round() as i32;
            let thick = if i < 3 { 4 } else { 3 };
            for d in 0..thick {
                let colour = if j == 0 && elite {
                    c3(BRASS[1], 1.0)
                } else if j == 0 {
                    c3(OIL[0], 1.5)
                } else if d == 0 {
                    dust(id, u, w, 0.95)
                } else {
                    grain(RUST[(1 + (sh(id, u, w) * 2.0) as usize).min(3)], id, u, w)
                };
                put(&mut pen, f, u + d + ju, w - d, colour);
            }
        }
    }
    // The hopper at its tip, and spoil falling from it while it works.
    let (tu, tw) = *joints.last().unwrap();
    for du in -2i32..3 {
        for dw in -3..1 {
            if du.abs() == 2 && dw == -3 {
                continue;
            }
            put(&mut pen, f, tu + du + ju, tw + dw, if dw == 0 { dust(id, du, dw, 1.0) } else { grain(RUST[2], id, tu + du, tw + dw) });
        }
    }
    if pushing && rg.b > 0.0 {
        for i in 0..12 {
            let s = sh(id, i, 41);
            let ph = (t * 1.3 + s * 5.0).rem_euclid(1.0);
            let drop = (ph * ph * 30.0) as i32;
            put(&mut pen, f, tu - 1 - (ph * 4.0 + s * 2.0) as i32 + ju, tw - 4 - drop, rubble(id, i + (t * 3.0) as i32));
        }
    }

    // ---- The conveyor on its spine: rubble riding back from the blade, up
    // the boom (denser as it lifts more). ----
    let density = if pushing { (rg.b as f32 / 40.0).clamp(0.15, 1.0) } else { 0.05 };
    let spine = 86 + 84;
    let n = 90;
    for i in 0..n {
        let s = sh(id, i, 51);
        if s > density {
            continue;
        }
        let along = ((i as f32 / n as f32) + t * 0.05 * pace).rem_euclid(1.0);
        let total = spine as f32 + 45.0;
        let d = along * total;
        let (u, w) = if d < spine as f32 {
            let u = 86 - d as i32;
            let top = if u >= 66 { head_w(u) + ho - lift - jw } else { hull.top(u) + dr(u) };
            (u, top + 1 + lift + jw)
        } else {
            // Up the boom.
            let k = ((d - spine as f32) / 45.0).clamp(0.0, 1.0);
            let idx = ((k * segs as f32) as usize).min(segs);
            (joints[idx].0, joints[idx].1 + 1)
        };
        put(&mut pen, f, u + ju, w, rubble(id, i));
        put(&mut pen, f, u + 1 + ju, w, rubble(id, i + 7));
        if s < density * 0.5 {
            put(&mut pen, f, u + ju, w + 1, rubble(id, i + 13));
        }
    }

    // ---- GORGE: the second blade, under the first, reaching ahead through
    // the rock to the lower floor; its overhang. ----
    if oc && !flying {
        let lead = rg.c.round() as i32;
        let low = foot - layer.round() as i32;
        let reach = edge_u + lead.max(3);
        // Its arm: down from under the head, then forward along the lower floor.
        for w in low..foot {
            for du in 0..3 {
                put(&mut pen, f, 88 + du + ju, w + jw, if du == 2 { grain(STEEL[1], id, du, w) } else { grain(RUST[3], id ^ 2, du, w) });
            }
        }
        for u in 88..reach {
            for dw in 0..3 {
                let colour = if dw == 0 { grain(STEEL[0], id, u, low) } else { grain(PRIMER[2], id, u, low + dw) };
                put(&mut pen, f, u + ju, low + dw + jw, colour);
            }
        }
        // Its teeth at the tip.
        for dw in 0..4 {
            put(&mut pen, f, reach + ju, low + dw + jw, c3(if dw == 0 { TEMPER[0] } else { STEEL[0] }, 1.0));
        }
        let go = dr(27) + lift + jw;
        draw_graft(&mut pen, f, &g, id, graft_at.0 + ju, graft_at.1 + go, 12);
        draw_filament(&mut pen, f, &g, (graft_at.0 + 11, graft_at.1 + 4 + go), (reach - 2, low + 3 + jw));
    }
    drop(pen);

    // Dust off the blade while it bites (near-grey, thin) and off the boom's spill.
    if pushing && rg.b > 0.0 {
        let k = (rg.b as f32 / 40.0).clamp(0.3, 1.0);
        let (cx, cy) = f.world((edge_u + 4) as f32 * f.face, foot as f32 + 1.0);
        crate::smoke::wisp(cx, cy, f.now, 1.2 * k, f.face as f64, 0.0);
        let gt = ground_w(-110.0);
        let (bx, by) = f.world((tu - 2) as f32 * f.face, gt + 2.0);
        crate::smoke::wisp(bx, by, f.now, 0.8 * k, -f.face as f64, 0.0);
    }
}
