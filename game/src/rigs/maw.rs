//! The maw, "the Terrace-eater" (docs/art-direction/2026-12-28-unit-set/
//! direction.md): 200 x 70 blocks, a bulldozer-millipede. Its back is armoured
//! in 3-4 groups of 2-4 overlapping plates (each seeded 10-22 blocks long, an
//! OIL shadow where one laps the next, each group's crown its own height and
//! tooth rhythm), and between the groups its conveyor shows: rubble in the
//! ground's own colour riding rearward at 4-8 m/s along the open trough (the
//! art director's answer 6; the art critic, 28 Dec: it read as a freight
//! wagon). Under it dozens of short sinew legs step in metachronal waves; a
//! massive head with a slit of swarm-colour eyes; in front the jaw-blade,
//! overlapping tooth plates down to the floor it scrapes, worn to bare STEEL,
//! on thick sinew rams. A bow wave of earth rolls ahead of the blade while it
//! bites, and the spoil pours off the tip of its sheathed boom (2-3 overlapping
//! plates, as the siphon's proboscis) in a continuous plume (the cinematic
//! critic: no power in the work; spectacle part `maw_bow`).
//!
//! Elite: the front groups raised 3 with a lit STEEL lip, refit plates, BRASS
//! collars, a second lamp group at the boom's root, and the fix shown: ripper
//! tines under the blade for the deeper layer; the legs step steadier.
//! Overclocked (GORGE): the infection (rigs.rs `draw_infection`: a knot in the
//! front group, veins along the keel and down the blade and the second blade's
//! arm), the second blade reaching ahead under the first, through the rock, to
//! the lower floor; on a surge the overhang over it collapses in a burst of
//! dust and falling rock (the sim's cells fall; its failure, OC-A).

use super::*;
use crate::parts::{BRASS, OIL, PRIMER, RUST, STEEL, TEMPER};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Blocks laid this frame by every maw (DFT_RIGBLOCKS=1 logs them; the performance count).
static BLOCKS: AtomicUsize = AtomicUsize::new(0);
static LOGGED: std::sync::Mutex<f64> = std::sync::Mutex::new(-1.0);

fn put(pen: &mut Pen, f: &Frame, u: i32, w: i32, c: [f32; 4]) {
    BLOCKS.fetch_add(1, Ordering::Relaxed);
    pen.block(u as f32 * f.face, w as f32, c);
}

/// The ground's colour where it works (the sim's, packed in its last point), a near-grey brown
/// before it has lifted anything.
fn ground_col(rg: &RigView) -> [f32; 3] {
    let p = rg.pts.get(22).map_or(0, |q| q.1.max(0.0) as u32);
    if p == 0 {
        return [0.42, 0.39, 0.35];
    }
    [((p >> 16) & 255) as f32 / 255.0, ((p >> 8) & 255) as f32 / 255.0, (p & 255) as f32 / 255.0]
}

/// Dust caked on it: the ground's own colour, darkened.
fn dust(gc: [f32; 3], id: u32, u: i32, w: i32, k: f32) -> [f32; 4] {
    c3(gc, (0.62 + 0.18 * sh(id ^ 0xD057, u, w)) * k)
}

/// Rubble on the conveyor, in the bow wave and the spoil: the ground's colour, each piece its
/// own shade.
fn rubble(gc: [f32; 3], id: u32, n: i32) -> [f32; 4] {
    c3(gc, 0.72 + 0.42 * sh(id ^ 0x2C, n, 5))
}

/// Its back: from its tail (u -84) to its head (u 68), groups of overlapping plates with open
/// stretches of conveyor between them.
struct Hull {
    /// Plates: first u, length, arch height, group.
    plates: Vec<(i32, i32, f32, usize)>,
    /// Groups: first u, last u (exclusive), crown offset, tooth period, tooth height.
    groups: Vec<(i32, i32, i32, i32, i32)>,
    elite: bool,
}

const BACK: i32 = -84;
const FRONT: i32 = 68;

impl Hull {
    fn new(id: u32, elite: bool) -> Hull {
        let n_groups = 4usize;
        let gaps: Vec<i32> = (0..n_groups as i32 - 1).map(|k| 19 + (sh(id ^ 0x6A9, k, 0) * 6.99) as i32).collect();
        let armour = (FRONT - BACK) - gaps.iter().sum::<i32>();
        let wts: Vec<f32> = (0..n_groups as i32).map(|k| 0.7 + 0.6 * sh(id ^ 0x6A9, k, 1)).collect();
        let wsum: f32 = wts.iter().sum();
        let mut groups = Vec::new();
        let mut plates = Vec::new();
        let mut u = BACK;
        let mut left = armour;
        for g in 0..n_groups {
            let gl = if g + 1 == n_groups { left } else { ((armour as f32 * wts[g] / wsum).round() as i32).min(left) };
            left -= gl;
            let crown = ((sh(id ^ 0xC40, g as i32, 0) - 0.5) * 4.99).round() as i32;
            let period = 3 + (sh(id ^ 0xC40, g as i32, 1) * 3.99) as i32;
            let tooth = 1 + (sh(id ^ 0xC40, g as i32, 2) * 1.99) as i32;
            groups.push((u, u + gl, crown, period, tooth));
            // Plates: 2-4, each 10-22 long, lapping the one behind by 2.
            let n = ((gl as f32 / 16.0).round() as i32).clamp(2, 4);
            let mut pu = u;
            for k in 0..n {
                let rest = u + gl - pu;
                let nominal = (gl + 2 * (n - 1)) as f32 / n as f32;
                let l = if k + 1 == n { rest } else { ((nominal * (0.75 + 0.5 * sh(id ^ 0x91A, g as i32 * 5 + k, 0))).round() as i32).clamp(10, 22).min(rest - 8) };
                plates.push((pu, l.max(4), 1.0 + 2.0 * sh(id ^ 0x91A, g as i32 * 5 + k, 1), g));
                pu += l - 2;
            }
            u += gl;
            if g < gaps.len() {
                u += gaps[g];
            }
        }
        Hull { plates, groups, elite }
    }

    /// The group `u` is armoured by, if any.
    fn group(&self, u: i32) -> Option<usize> {
        self.groups.iter().position(|g| u >= g.0 && u < g.1)
    }

    /// The topmost plate at `u` (the forward one where two lap): (index, u from its start).
    fn plate(&self, u: i32) -> Option<(usize, i32)> {
        self.plates.iter().enumerate().rev().find(|(_, p)| u >= p.0 && u < p.0 + p.1).map(|(i, p)| (i, u - p.0))
    }

    /// The hump every plate rides on: low at the tail, highest at 0.75 of the way to the head.
    fn base(u: i32) -> f32 {
        let k = ((u - BACK) as f32 / (FRONT - BACK) as f32).clamp(0.0, 1.0);
        let hump = 1.0 - ((k - 0.75) / 0.75).powi(2);
        22.0 + 18.0 * hump.max(0.0)
    }

    /// The top of its armour at u (none in the open stretches): each plate a rounded arch, each
    /// group tapering into the trough at its ends.
    fn top(&self, u: i32) -> Option<i32> {
        let g = self.group(u)?;
        let (pi, x) = self.plate(u)?;
        let (_, l, h, _) = self.plates[pi];
        let gr = self.groups[g];
        let k = (x as f32 + 0.5) / l as f32 * 2.0 - 1.0;
        let arch = h * (1.0 - k * k) - 1.5 * k * k;
        // (The group's ends sloping down to the trough: no box corners.)
        let end = (u - gr.0).min(gr.1 - 1 - u) as f32;
        let taper = if end < 4.0 { (4.0 - end) * 1.6 } else { 0.0 };
        // (The group's own crown: its offset and its teeth.)
        let tooth = if (u - gr.0).rem_euclid(gr.3) == 0 && x > 1 && end >= 3.0 { gr.4 } else { 0 };
        let raise = if self.elite && g >= 2 { 3 } else { 0 };
        Some(((Self::base(u) + arch - taper).round() as i32 + gr.2 + tooth + raise).max(Self::trough(u) + 1))
    }

    /// The top of the open trough at u (where the conveyor shows): a few blocks under the armour,
    /// so the body stays one long back with its conveyor showing through.
    fn trough(u: i32) -> i32 {
        (Self::base(u) - 6.0).round() as i32
    }

    /// Its top for things riding on it (the boom's root, lamps): the armour, else the trough.
    fn any_top(&self, u: i32) -> i32 {
        self.top(u).unwrap_or(Self::trough(u))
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
    let gc = ground_col(rg);
    let biting = pushing && rg.b > 0.0;
    let bow_k = crate::tune::spectacle(dft_sim::spectacle::Part::MawBow) as f32;
    let (ju, jw) = (g.shudder.0 as i32, g.shudder.1 as i32);
    // Zoomed out past a block a pixel, its big fills are laid one block in `st` each way (the
    // raster folds that many into a pixel anyway).
    let st = ((1.0 / f.cell_px.max(0.05)).floor() as i32).clamp(1, 4);
    let keep = |u: i32, w: i32| st == 1 || (u.rem_euclid(st) == 0 && w.rem_euclid(st) == 0);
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
    let b0 = belly - lift;
    let ridge = b0 + 17;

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
            put(&mut pen, f, uu + 1 + ju, w + jw, if knee { grain(RUST[3], id, uu, w) } else { c3(OIL[0], 1.6) });
        }
        // The foot: a three-block hoof, dust-caked.
        for du in -1..2 {
            put(&mut pen, f, lu + off + du + ju, foot + jw, dust(gc, id, lu + du, foot, 1.0));
        }
    }

    // ---- The body: the belly and its grime band all along; the armour in groups of
    // overlapping plates; the open trough between them, its conveyor showing. ----
    for u in BACK..FRONT {
        let o = dr(u) + lift + jw;
        let dust_n = 1 + (sh(id ^ 0xD1, u / 3, 0) * 2.5) as i32;
        let (top, armoured) = match hull.top(u) {
            Some(tp) => (tp, true),
            None => (Hull::trough(u), false),
        };
        let plate = hull.plate(u);
        // (Its plate's start: the forward plate's rear edge laps the plate behind, a block
        // proud, the plate behind in its shadow there.)
        let lap = plate.is_some_and(|(pi, x)| x == 0 && pi > 0 && hull.plates[pi - 1].3 == hull.plates[pi].3);
        let shadow = !lap && plate.is_some_and(|(pi, _)| hull.plates.get(pi + 1).is_some_and(|q| q.0 == u + 1 && q.3 == hull.plates[pi].3));
        let primer_n = 3 + (sh(id ^ 0xA7, plate.map_or(0, |p| p.0 as i32), 0) * 9.0) as i32;
        let top = top + if lap { 1 } else { 0 };
        for w in b0..=top {
            let from_top = top - w;
            if !keep(u, w) && from_top > 1 && w > b0 + 1 {
                continue;
            }
            let colour = if !armoured {
                // The open stretch: the trough's wall of sinew, its belt, the grime band below.
                if from_top == 0 {
                    c3(OIL[1], 1.4)
                } else if from_top <= 2 {
                    if sh(id ^ 0x7B, u, w) < 0.3 { grain(RUST[3], id, u, w) } else { c3(OIL[0], 1.5) }
                } else if w < b0 + 2 {
                    c3(RUST[3], 0.5)
                } else if w < b0 + 8 && sh(id ^ 0x6A, u / 2, w) < 0.6 {
                    dust(gc, id, u, w, 0.8)
                } else if (w - b0 + u / 3).rem_euclid(4) == 0 {
                    // The trough's sinew wall, ridged, wet.
                    c3(OIL[0], 1.5)
                } else {
                    grain(RUST[2 + ((sh(id, u, w) * 1.9) as usize).min(1)], id, u, w)
                }
            } else if shadow {
                // The shadow where the plate ahead laps this one.
                if from_top < dust_n { dust(gc, id, u, w, 0.8) } else { c3(OIL[0], 1.3) }
            } else if from_top == 0 && elite && hull.group(u).is_some_and(|g| g >= 2) {
                // The Elite's lit lip along the raised armour.
                grain(STEEL[0], id, u, w)
            } else if from_top < dust_n {
                // Caked with the ground it scrapes.
                dust(gc, id, u, w, 1.1)
            } else if from_top == dust_n && (lap || sh(id ^ 0xD2, u, 0) < 0.6) {
                // The light catching the plate's edge.
                grain(PRIMER[0], id, u, w)
            } else if w < b0 + 2 {
                // The sinew under the carapace, wet.
                c3(RUST[3], 0.5)
            } else if w < b0 + 8 {
                // The grime band: caked dust over rust, the heaviest in the set.
                if sh(id ^ 0x6A, u / 2, w) < 0.72 { dust(gc, id, u, w, 0.8 + 0.1 * (w - b0) as f32 / 8.0) } else { grain(RUST[3], id, u, w) }
            } else if w == ridge {
                // The keel line along its flank, catching the light.
                grain(RUST[0], id, u, w)
            } else if w == ridge - 1 {
                grain(RUST[3], id, u, w)
            } else if lap && elite && w % 4 == 0 {
                // A rivet every 4 along the refit seams.
                grain(BRASS[1], id, u, w)
            } else if elite && refit_plate(id, u, w) {
                grain(PRIMER[1], id, u, w)
            } else {
                // PRIMER over the upper carapace, RUST below; rust streaks running down from the
                // edge; grime splashed up the flank.
                let streak = sh(id ^ 0x51, u, 0) < 0.14 && from_top > 3;
                let splash = w < b0 + 12 && sh(id ^ 0x52, u, w) < 0.35;
                if splash {
                    dust(gc, id, u, w, 0.85)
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
        // A spiracle in each plate's flank, at its own place: a dark pore with a sinew lip.
        if let Some((pi, x)) = plate {
            let at = 2 + (sh(id ^ 0x5B1, pi as i32, 0) * (hull.plates[pi].1 - 5).max(1) as f32) as i32;
            if x == at || x == at + 1 {
                let pw = b0 + 11 + (sh(id ^ 0x5B1, pi as i32, 1) * 3.0) as i32;
                for dw in 0..3 {
                    put(&mut pen, f, u + ju, pw + dw + o, if dw == 1 { c3(OIL[1], 0.9) } else { grain(RUST[3], id, u, dw) });
                }
            }
        }
    }

    // ---- The head: a massive carapace over the blade's roots, u 66-90,
    // domed at the back and sloping to a brow over the blade. ----
    let ho = dr(78) + lift + jw;
    let head_top = hull.any_top(65) + dr(65) - dr(78);
    let head_w = |u: i32| -> i32 {
        let x = (u - 66) as f32;
        (head_top as f32 + 10.0 - (x - 4.0).max(0.0).powi(2) / 18.0).round() as i32
    };
    for u in 66..91 {
        let top = head_w(u);
        for w in b0..=top {
            let from_top = top - w;
            if !keep(u, w) && from_top > 2 {
                continue;
            }
            let colour = if from_top <= 1 {
                dust(gc, id, u, w, 1.1)
            } else if elite && from_top == 2 {
                grain(STEEL[0], id, u, w)
            } else if from_top == 2 {
                grain(PRIMER[0], id, u, w)
            } else if w < b0 + 8 {
                if sh(id ^ 0x6A, u / 2, w) < 0.72 { dust(gc, id, u, w, 0.85) } else { grain(RUST[3], id, u, w) }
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
            put(&mut pen, f, u + ju, hull.any_top(u) - 3 + dr(u) + lift + jw, f.light(0.9));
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
            let colour = if u == fu || w == foot {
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
                dust(gc, id, u, w, 0.9)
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
    // The blade's rams: thick sinew from under the head to the moldboard's back, swelling at
    // the middle (3 blocks) where a STEEL collar binds it, 2 at either end.
    for (k, (hu, hw)) in [(84, b0 + 3), (79, b0 + 14)].into_iter().enumerate() {
        let a = (hu as f32, (hw + ho) as f32);
        let bw = foot + rows * (1 + k as i32) / 3;
        let b = ((front(bw) - 11) as f32, bw as f32);
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) as i32).max(2);
        for i in 0..=n {
            let s = i as f32 / n as f32;
            let (u, w) = ((a.0 + (b.0 - a.0) * s).round() as i32, (a.1 + (b.1 - a.1) * s + 1.5 * (std::f32::consts::PI * s).sin()).round() as i32);
            let thick = if (0.3..0.7).contains(&s) { 3 } else { 2 };
            for d in 0..thick {
                let c = if (s - 0.5).abs() < 0.06 { grain(STEEL[1], id, u, d) } else if d == thick - 1 { grain(RUST[2], id, u, w) } else { grain(RUST[3], id, u, w + d) };
                put(&mut pen, f, u + ju, w + d + jw, c);
            }
        }
    }
    // The bow wave: earth heaped against the blade and rolling ahead of it while it bites, its
    // front face tumbling (on the lever: `maw_bow`).
    if biting {
        let k = (rg.b as f32 / 40.0).clamp(0.3, 1.0);
        let h = ((3.0 + 5.0 * k) * bow_k).round() as i32;
        let run = (h as f32 * 2.2).round() as i32;
        for du in 1..=run {
            let u = edge_u + 2 + du;
            let gw = ground_w(u as f32).round() as i32;
            let base = foot.min(gw);
            let tp = gw + ((h as f32) * (1.0 - du as f32 / run as f32).powf(0.8)).round() as i32 + if sh(id, u, (t * 3.0) as i32) < 0.3 { 1 } else { 0 };
            for w in base..=tp {
                if !keep(u, w) && w < tp - 1 {
                    continue;
                }
                put(&mut pen, f, u + ju, w + jw, rubble(gc, id, u * 7 + w + ((t * 2.0) as i32 * (w == tp) as i32)));
            }
        }
        // Clods tumbling down its front and off ahead.
        for i in 0..(6.0 + 10.0 * k * bow_k) as i32 {
            let s = sh(id, i, 31);
            let ph = (t * (0.8 + 0.5 * s) * pace.max(0.5) + s * 7.0).rem_euclid(1.0);
            let du = (ph * run as f32 * 1.2) as i32;
            let u = edge_u + 2 + du;
            let gw = ground_w(u as f32);
            let w = (gw + h as f32 * (1.0 - ph).powi(2) + 1.0).round() as i32;
            put(&mut pen, f, u + ju, w + jw, rubble(gc, id, i * 13));
        }
        // And up the blade's face to the throat under the head.
        for i in 0..(rg.b as i32).clamp(4, 20) {
            let s = sh(id, i, 32);
            let ph = (t * 0.9 * pace + s * 7.0).rem_euclid(1.0);
            let uu = edge_u - (ph * 6.0) as i32 + (s * 3.0) as i32;
            let ww = foot + (ph * (rows as f32 + 2.0)) as i32;
            put(&mut pen, f, uu + ju, ww + jw, rubble(gc, id, i + (t * 2.0) as i32));
        }
    }

    // ---- The conveyor: rubble riding rearward along its trough at 4-8 m/s (seen in the open
    // stretches; hidden under the armour), then up the boom. ----
    let belt_speed = 6.0 * pace;
    let density = if pushing { (rg.b as f32 / 40.0).clamp(0.2, 1.0) } else { 0.04 };
    let spine = 86 - BACK;
    for i in 0..110 {
        let s = sh(id, i, 51);
        if s > density {
            continue;
        }
        let along = ((i as f32 * spine as f32 / 110.0) + t * belt_speed).rem_euclid(spine as f32);
        let u = 86 - along as i32;
        if u >= 66 || hull.top(u).is_some() {
            continue;
        }
        let w = Hull::trough(u) + 1 + dr(u) + lift + jw;
        let size = 1 + (sh(id, i, 52) * 2.99) as i32;
        for bu in 0..size {
            for bw in 0..size.min(2) {
                put(&mut pen, f, u + bu + ju, w + bw, rubble(gc, id, i * 5 + bu));
            }
        }
    }

    // ---- The spreader boom: a sheathed arm of three overlapping plates from its tail, rising
    // behind, bending at its joints (never a bar), the hopper at its tip. ----
    let bo = dr(-80) + lift + jw;
    let root = (-80.0f32, (hull.any_top(-80) - 2) as f32);
    let tip = (-100.0f32, 56.0f32);
    let sway = ((t * 0.7).sin() * 0.6 + (t * 0.31 + 2.0).sin() * 0.4) * if elite { 0.8 } else { 1.4 };
    let knee = (root.0 - 4.0, root.1 + 0.55 * (tip.1 - root.1) + 3.0 + sway);
    let joints = [root, (root.0 - 2.0, root.1 + 0.3 * (tip.1 - root.1) + 1.0), knee, (tip.0 + sway * 0.6, tip.1)];
    let mut boom_pts: Vec<(i32, i32)> = Vec::new();
    for (si, w) in joints.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let l = (b.0 - a.0).hypot(b.1 - a.1).max(0.5);
        let (nx, ny) = (-(b.1 - a.1) / l, (b.0 - a.0) / l);
        let steps = (l * 1.5).ceil() as i32;
        // Plates 4 wide at the root, 3 then 2 toward the tip; each laps the next by a block.
        let half = [2.0, 1.5, 1.0][si.min(2)];
        for stp in 0..=steps + 1 {
            let s = stp as f32 / steps as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * s, a.1 + (b.1 - a.1) * s);
            let lip = stp == 0;
            let mut o = -half;
            while o <= half + 0.01 {
                let (u, ww) = ((x + nx * o).round() as i32, (y + ny * o).round() as i32 + bo);
                let colour = if lip {
                    if elite { c3(BRASS[1], 1.0) } else { c3(OIL[0], 1.5) }
                } else if (o - half).abs() < 0.3 {
                    dust(gc, id, u, ww, 0.95)
                } else if (o + half).abs() < 0.3 {
                    grain(RUST[3], id, u, ww)
                } else {
                    grain(RUST[(1 + si).min(3)], id, u, ww)
                };
                put(&mut pen, f, u + ju, ww, colour);
                o += 0.5;
            }
            if stp % 3 == 0 {
                boom_pts.push(((x).round() as i32, (y).round() as i32 + bo + 1));
            }
        }
    }
    let (tu, tw) = ((tip.0 + sway * 0.6).round() as i32, tip.1.round() as i32 + bo);
    for du in -2i32..3 {
        for dw in -3..1 {
            if du.abs() == 2 && dw == -3 {
                continue;
            }
            put(&mut pen, f, tu + du + ju, tw + dw, if dw == 0 { dust(gc, id, du, dw, 1.0) } else { grain(RUST[2], id, tu + du, tw + dw) });
        }
    }
    // Rubble riding up the boom.
    if pushing && !boom_pts.is_empty() {
        for i in 0..8 {
            let k = ((i as f32 / 8.0) + t * 0.6 * pace).rem_euclid(1.0);
            let (u, w) = boom_pts[((k * boom_pts.len() as f32) as usize).min(boom_pts.len() - 1)];
            put(&mut pen, f, u + ju, w + 1, rubble(gc, id, i + 40));
        }
    }
    // The spoil plume: a continuous pour off the tip to the ground behind it, wider as it falls.
    let gt = ground_w(-108.0).round() as i32;
    if biting {
        let k = (rg.b as f32 / 40.0).clamp(0.4, 1.0) * bow_k.sqrt();
        let drop = (tw - 4 - gt).max(4);
        for i in 0..(70.0 * k) as i32 {
            let s = sh(id, i, 41);
            let ph = (t * 1.1 + s * 5.0).rem_euclid(1.0);
            let fall = (ph * ph * drop as f32) as i32;
            let spread = (sh(id, i, 42) - 0.5) * (2.0 + 6.0 * ph);
            put(&mut pen, f, tu - 1 + spread.round() as i32 - (ph * 3.0) as i32 + ju, tw - 4 - fall, rubble(gc, id, i + (t * 3.0) as i32));
        }
    }

    // ---- GORGE: the second blade, under the first, reaching ahead through the rock to the
    // lower floor; the infection; its overhang collapsing on a surge. ----
    let mut collapse = None;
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
        // The infection: a knot sunk in the front group's flank, veins along the keel to the
        // head and down the blade's back to its edge, down the second blade's arm to its teeth,
        // and back along the keel toward the boom.
        let ku = hull.groups.last().map_or(30, |gr| gr.0 + 4);
        let k = (ku + ju, ridge + 4 + dr(ku) + lift + jw);
        let keel = |u: i32| ridge + dr(u) + lift + jw;
        // (Each vein wanders a block or two off its seam every few blocks: grown, not wired.)
        let jog = |u: i32, w: i32, n: i32| (u, w + ((sh(id ^ 0x7E1, u, n) - 0.5) * 4.0).round() as i32);
        let mut blade: Vec<(i32, i32)> = vec![(k.0, keel(ku))];
        let mut u = ku + 6;
        while u < 64 {
            blade.push(jog(u + ju, keel(u), 1));
            u += 5 + (sh(id ^ 0x7E2, u, 0) * 4.0) as i32;
        }
        blade.extend_from_slice(&[(66 + ju, b0 + 11 + ho), jog(74 + ju, b0 + 8 + ho, 2), (front(foot + rows / 2) - 10 + ju, foot + rows / 2 + jw), (edge_u + ju, foot + 1 + jw)]);
        let arm: &[(i32, i32)] = &[(k.0 + 2, keel(ku) - 3), jog(ku + 14 + ju, b0 + 6 + dr(ku + 14) + lift + jw, 3), (86 + ju, b0 + 4 + ho), (89 + ju, low + 1 + jw), (reach - 1 + ju, low + 1 + jw)];
        let back: &[(i32, i32)] = &[(k.0 - 2, keel(ku) + 2), jog(ku - 7 + ju, keel(ku - 7) + 1, 4), (ku - 13 + ju, keel(ku - 13) - 2)];
        draw_infection(&mut pen, f, &g, id, k, &[&blade, arm, back], false);
        if g.surging && lead > 12 {
            collapse = Some((edge_u, reach, low));
        }
    }
    let blocks_now = BLOCKS.load(Ordering::Relaxed);
    drop(pen);

    // The collapse (GORGE's failure, on a surge): rock falling off the overhang's underside into
    // the slot, and dust bursting up all along it.
    if let Some((u0, u1, low)) = collapse {
        let mut pen = Pen::new(&mut *pos, &mut *col, f.p, f.half, f.angle);
        for i in 0..24 {
            let s = sh(id, i, 91);
            let ph = ((f.now as f32) * 1.7 + s * 3.0).rem_euclid(1.0);
            let u = u0 + 2 + ((u1 - u0 - 2) as f32 * sh(id, i, 92)) as i32;
            let gw = ground_w(u as f32);
            let w = (gw - (gw - low as f32) * ph * ph).round() as i32;
            put(&mut pen, f, u + ju, w + jw, rubble(gc, id, i * 3));
        }
        drop(pen);
        for i in 0..4 {
            let u = u0 + 2 + ((u1 - u0) as f32 * (i as f32 + 0.5) / 4.0) as i32;
            let (x, y) = f.world(u as f32 * f.face, ground_w(u as f32) + 1.0);
            crate::smoke::wisp(x, y, f.now, 2.2, if i % 2 == 0 { 1.0 } else { -1.0 }, 0.0);
        }
        let (x, y) = f.world(((u0 + u1) / 2) as f32 * f.face, ground_w(((u0 + u1) / 2) as f32));
        crate::fx::emit(x, y, 14.0, [150.0, 235.0, 190.0], 0.35);
    }

    // Dust off the blade and the bow wave while it bites (near-grey, thin), and where the spoil
    // lands behind it.
    if biting {
        let k = (rg.b as f32 / 40.0).clamp(0.3, 1.0);
        let (cx, cy) = f.world((edge_u + 6) as f32 * f.face, ground_w((edge_u + 6) as f32) + 2.0);
        crate::smoke::wisp(cx, cy, f.now, 1.2 * k * bow_k.sqrt(), f.face as f64, 0.0);
        let (bx, by) = f.world((tu - 2) as f32 * f.face, gt as f32 + 2.0);
        crate::smoke::wisp(bx, by, f.now, 1.0 * k * bow_k.sqrt(), -f.face as f64, 0.0);
    }

    // (The count, every 2 s of real time while asked for.)
    if std::env::var_os("DFT_RIGBLOCKS").is_some() {
        let mut last = LOGGED.lock().unwrap_or_else(|e| e.into_inner());
        if f.real_t - *last > 2.0 {
            *last = f.real_t;
            eprintln!("maw {} blocks laid this frame: {} (1 in {} kept)", id, blocks_now, st);
        }
        BLOCKS.store(0, Ordering::Relaxed);
    } else {
        BLOCKS.store(0, Ordering::Relaxed);
    }
}
