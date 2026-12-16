//! The energy units' art, standing alone (no Bevy, no game state), so the
//! game and the machine viewer draw them the same: the Accumulator and the
//! energy storage ships.
//!
//! The second pass (the art and cinematic critics, 15 Dec, build stage;
//! Benjamin: "they look awful"). Everything is drawn block by block through
//! `Raster`, onto the world's grid (never a rotated sprite).
//!
//! The Accumulator:
//! - a carapace of overlapping scale plates following its dome (lit upper
//!   lips, dark lower ones), a crest of bone spines, arched rib hoops sweeping
//!   up and back, soot below its stacks and grime toward its belly;
//! - a plate skirt over its hips and sinew loops between them;
//! - its furnace the body's own light: irregular slits between the plates,
//!   hottest at their deep middles, the warmth reaching up the flank as its
//!   buffer fills (eased, never popping), catching the plates and ribs round
//!   them;
//! - a dorsal heart vessel whose cracks show the device at its tier;
//! - three horn stacks with flared, sooted mouths;
//! - a lowered head on vertebrae with an eye cluster under a heavy brow and
//!   mandibles that part as fuel arrives;
//! - plated legs with knee knuckles and wide pads, the far pair behind the
//!   body.
//! One heartbeat drives it all (the cinematic critic's challenge): breath,
//! glow, smoke, with the tier setting its tempo and character.
//!
//! The energy storage ships: ribbed egg-shaped sacs, darker as the mass
//! ships are, with clusters of cell nodules filling from the bottom up with a
//! wobbling line, a prow with eyes, moorings between them; grown from the
//! keel up.

use crate::machines::{lin, Metal, Raster, Screen};
use bevy::math::Vec2;
use std::collections::HashMap;

/// The fire and plasma steps (the same as look.rs's FIRE and PLASMA, copied
/// so this module stands alone for the viewer, as machines.rs's VENT_FLAME).
pub struct Steps(pub &'static [[f32; 3]]);
impl Steps {
    pub fn at(&self, q: f64) -> [f32; 3] {
        let n = self.0.len();
        let i = ((q.clamp(0.0, 0.9999)) * n as f64) as usize;
        self.0[i.min(n - 1)]
    }
}
pub const FIRE: Steps = Steps(&[[1.0, 1.0, 0.94], [1.0, 0.93, 0.62], [1.0, 0.8, 0.32], [1.0, 0.56, 0.16], [0.82, 0.27, 0.08], [0.45, 0.15, 0.08], [0.27, 0.22, 0.2], [0.38, 0.36, 0.35]]);
pub const ION: Steps = Steps(&[[1.0, 1.0, 1.0], [0.85, 0.93, 1.0], [0.6, 0.82, 1.0], [0.35, 0.55, 0.85], [0.18, 0.28, 0.6], [0.32, 0.36, 0.45]]);
pub const PLASMA: Steps = Steps(&[[1.0, 1.0, 1.0], [0.9, 0.86, 1.0], [0.74, 0.64, 1.0], [0.52, 0.38, 0.92], [0.38, 0.24, 0.66], [0.27, 0.19, 0.42], [0.3, 0.27, 0.36]]);

fn unit(a: u64, b: u64) -> f64 {
    dft_sim::noise::unit(dft_sim::noise::hash(a, b as i64, 0, 0xEA27))
}

#[allow(dead_code)]
fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ---- The Accumulator: a block model (Benjamin, 15 Dec: "the accumulator
// needs to be a 3d model like everything else. and it should sit visually
// somwhere between the walking mausoleum from Elden Ring and the Factory
// Strider from Helldivers 2. More mechanical than biological but still using
// biomechanical organs. I envision the heart being the reactor hanging below
// the strider and the upper part being the mechanisms, receiving and export
// bays, smokestacks (which should change based on the tech being used), and
// other procedural elements."). Our own design: those two are its feel (a
// walking building, a factory striding on long legs), not its shape.

use crate::machines::{self, vox_turn, Params, Vox, B};

/// The body seed the game's Accumulators are made from; an Accumulator's
/// design is its id among the variants (as a hauler's is).
pub const ACC_SEED: u64 = 0xACC5_EED0;

/// Its numbers (data/machines.toml `[accumulator]`, read like the hauler's:
/// the viewer rereads them every time it draws, `--set` tries others).
fn ap(p: &Params, k: &str) -> f64 {
    p.get(&format!("accumulator.{k}"))
}
fn api(p: &Params, k: &str) -> i32 {
    p.geti(&format!("accumulator.{k}"))
}

/// How many designs a body seed makes.
#[allow(dead_code)]
pub fn acc_variants() -> usize {
    api(&machines::params(), "variants").max(1) as usize
}

/// The chassis length (m) in force.
#[allow(dead_code)]
pub fn acc_len() -> f64 {
    ap(&machines::params(), "length")
}

/// A picture tall enough for it standing (m): its ride, hull and stacks.
#[allow(dead_code)]
pub fn acc_frame_h() -> f64 {
    let p = machines::params();
    ap(&p, "ride") + ap(&p, "hull_h_max") * ap(&p, "mid_h") + ap(&p, "stack_base_h") + ap(&p, "horn_h").max(ap(&p, "chimney_h_max")).max(ap(&p, "tower_h")) + 20.0
}

/// One baked picture of a block model: its cells (x, y from the anchor,
/// block, hold index, light step, grime) and its sockets (x, y, depth, near).
pub struct Pic {
    pub cells: Vec<(i32, i32, B, i32, i8, f32)>,
    pub socks: Vec<(f32, f32, f32, bool)>,
}

/// The Accumulator's models baked: chassis and reactor pictures by turn
/// (index 0 is turn -3), and the live cells' places in the chassis pictures.
pub struct AccModel {
    pub chassis: Vec<Pic>,
    pub reactor: Vec<Pic>,
    /// The block models themselves (for the 3D viewer).
    #[allow(dead_code)]
    pub vox: Vox,
    #[allow(dead_code)]
    pub rvox: Vox,
}

/// Keep only a model's outer skin (the turn shows only front-most blocks;
/// the viewer's 3D view draws fewer).
fn hollow(v: &mut Vox) {
    let inner: Vec<(i32, i32, i32)> = v.cells.keys().copied().filter(|&(x, y, z)| {
        [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)].iter().all(|&(dx, dy, dz)| v.cells.contains_key(&(x + dx, y + dy, z + dz)))
    }).collect();
    for c in inner {
        v.cells.remove(&c);
    }
}

/// Design `k` of body seed `seed` (its own seed, as a hauler design's).
pub fn acc_design_seed(seed: u64, k: usize) -> u64 {
    dft_sim::noise::hash(seed, k as i64, 1, 0xACC0)
}

/// Build the chassis and reactor of the design with seed `dseed`, for
/// device tier `tier`, from the numbers `p`.
pub fn acc_vox(dseed: u64, tier: u8, p: &Params) -> (Vox, Vox) {
    let seed = dseed;
    let r = |s: u64| unit(seed, s);
    let ri = |s: u64, lo: i32, hi: i32| if hi <= lo { lo } else { lo + (r(s) * (hi - lo + 1) as f64).floor().min((hi - lo) as f64) as i32 };
    // A design's pick from a _min/_max pair.
    let rng = |s: u64, k: &str| ri(s, api(p, &format!("{k}_min")), api(p, &format!("{k}_max")));
    let a = |m: Metal| B::M(m);
    let mut v = Vox::default();
    let l = api(p, "length").max(80);
    let zf = api(p, "depth").max(16) - 1;
    // The massing (the director's Cathedral Foundry, 16 Dec): three heights
    // stepping up from the rear (low, sloping down to the export pods) through
    // the middle to the tall front (the receiving maw and the cab); front and
    // back not mirrored.
    let h_front = rng(90, "hull_h").max(12);
    let h_mid = (h_front as f64 * ap(p, "mid_h")).round() as i32;
    let h_rear = (h_front as f64 * ap(p, "rear_h")).round() as i32;
    let front_len = rng(91, "front_len").min(l / 2);
    let rear_len = rng(92, "rear_len").min(l / 3);
    let x_front = l - front_len;
    let chamfer = api(p, "chamfer").max(0);
    let top_at = |x: i32| -> i32 {
        if x >= x_front {
            h_front
        } else if x >= rear_len {
            h_mid
        } else {
            // (The rear slopes down to its end.)
            h_rear + (h_mid - 2 - h_rear) * x / rear_len.max(1)
        }
    };
    for x in 0..l {
        let end = x.min(l - 1 - x);
        let cut = (chamfer - end).max(0);
        let top = top_at(x) - cut / 2;
        for y in cut / 2..=top {
            let inset = if y < 3 { 3 - y } else { 0 } + cut / 3;
            // (The upper carapace darkest, the hull's face the middle value:
            // the value plan.)
            let roof = y > top - 3;
            v.fill(x, x, y, y, inset, zf - inset, a(if roof { Metal::Dark } else { Metal::Armour }));
        }
        // The roof's plates, a step proud at each section's edge.
        if x == x_front || x == rear_len {
            for y in 0..=top_at(x).max(top_at(x - 1)) {
                v.put(x, y, zf + 1, a(Metal::Dark));
            }
        }
    }
    // Detail gathers at the front (the maw and the cab); the middle and rear
    // are quiet plate. A few seams and grilles on the front section.
    let n_seams = api(p, "seams").max(0);
    for i in 0..n_seams {
        let x = x_front + (front_len * (i + 1)) / (n_seams + 1);
        for y in 2..h_front - 3 {
            v.put(x, y, zf, a(Metal::Dark));
        }
    }
    for k in 0..rng(3, "grilles") {
        let gx = x_front + 3 + k * 9;
        for x in gx..(gx + 6).min(l - 4) {
            for y in (3..8).step_by(2) {
                v.put(x, y, zf, a(Metal::Dark));
            }
        }
    }
    // The section joints, dark, down the face.
    for &x in &[rear_len, x_front] {
        for y in 1..top_at(x) - 2 {
            v.put(x, y, zf, a(Metal::Dark));
        }
    }
    // Sinew cables along the front section, sagging between brackets.
    let (cs0, cs1) = (api(p, "cable_span_min").max(4), api(p, "cable_span_max").max(4));
    let sag_m = ap(p, "cable_sag") as f32;
    let cy = h_front * 5 / 26;
    let mut bx = x_front - 10;
    while bx < l - 12 {
        let span = ri(bx as u64 * 3, cs0, cs1).min(l - 12 - bx).max(4);
        for i in 0..=span {
            let u = i as f32 / span as f32;
            let sag = (sag_m * (std::f32::consts::PI * u).sin()) as i32;
            v.put(bx + i, cy - sag, zf + 1, a(Metal::Sinew));
        }
        v.fill(bx, bx + 1, cy - 1, cy + 1, zf + 1, zf + 1, a(Metal::Armour));
        bx += span;
    }
    // Underneath: bone ribs, an organ's, hanging a block or two.
    let (re0, re1) = (api(p, "rib_every_min").max(2), api(p, "rib_every_max").max(2));
    let mut x = 8;
    while x < l - 8 {
        for z in 6..zf - 6 {
            v.put(x, -1, z, a(Metal::Bone));
            if (z / 5) % 2 == 0 {
                v.put(x, -2, z, a(Metal::Bone));
            }
        }
        x += ri(x as u64 + 40, re0, re1);
    }
    // The hips: bone knuckles on the roof's edges, near and far (the legs
    // rise from them like buttresses and never cross the face).
    let kn = api(p, "knuckle").max(2);
    for hx in acc_hips(p) {
        let ty = top_at(hx.clamp(0, l - 1));
        for (z0, z1, near) in [(zf - 2, zf + 2, true), (-2, 2, false)] {
            v.fill(hx - kn, hx + kn, ty - kn, ty + 1, z0, z1, a(Metal::Bone));
            v.sockets.push((hx, ty - 1, if near { z1 } else { z0 }, near));
        }
    }
    // The cab at the front, low: a cluster of eyes under a brow.
    let cab_len = api(p, "cab_len").max(4);
    let cab_h = ((h_front as f64) * ap(p, "cab_h")).round() as i32;
    for x in l - 2..l + cab_len {
        let hh = cab_h - ((x - l + 2) as f32 * 0.5) as i32;
        v.fill(x, x, 4, hh.max(6), 8, zf - 6, a(Metal::Armour));
        v.put(x, hh.max(6) + 1, zf - 6, a(Metal::Bone));
    }
    let ey = cab_h / 2 + 2;
    for &(ex, ey) in &[(l + 1, ey), (l + 3, ey + 2), (l + 5, ey), (l + 2, ey - 3), (l + 4, ey - 3), (l + 6, ey - 2)] {
        v.put(ex, ey, zf - 5, B::Eye);
        v.put(ex + 1, ey, zf - 5, B::Eye);
        v.put(l + cab_len, ey, 12 + (ex - l).rem_euclid(12), B::Eye);
    }
    // The receiving maw: a deep mouth high in the front section's face,
    // showing the fuel (the hold), between jaws of bone teeth.
    let mw = rng(20, "maw_w").min(front_len - 6).max(6);
    let mh = rng(22, "maw_h").min(h_front - cab_h - 2).max(4);
    let (m0, m1) = (l - 4 - mw, l - 4);
    let (my0, my1) = (h_front - 3 - mh, h_front - 3);
    let mut hold = Vec::new();
    for y in my0..my1 {
        for x in m0..m1 {
            v.put(x, y, zf - 2, B::Hold);
            v.cells.remove(&(x, y, zf));
            v.cells.remove(&(x, y, zf - 1));
            hold.push((x, y, zf - 2));
        }
    }
    v.hold = hold;
    let teeth = api(p, "teeth").max(2);
    for i in 0..teeth {
        let tx = m0 + 1 + i * (mw - 2) / (teeth - 1).max(1);
        for d in 0..3 {
            v.put(tx, my1 - 1 - d, zf, a(Metal::Bone));
            v.put(tx, my0 + d, zf, a(Metal::Bone));
        }
    }
    for x in m0 - 1..=m1 {
        v.put(x, my1, zf + 1, a(Metal::Bone));
        v.put(x, my0 - 1, zf + 1, a(Metal::Bone));
    }
    for &cx in &[m0 - 1, m1] {
        v.put(cx, my1 + 1, zf, B::Lamp);
    }
    // A crane arm over the maw, segmented, a sinew cable along it.
    let seg_len = ap(p, "crane_seg").max(2.0) as f32;
    {
        let mut pt = ((m0 - 2) as f32, h_front as f32);
        let segs = rng(30, "crane_segs");
        for s in 0..segs {
            let ang = (75.0 - 40.0 * s as f32).to_radians();
            for i in 0..seg_len as i32 {
                let (x, y) = (pt.0 + ang.cos() * i as f32, pt.1 + ang.sin() * i as f32);
                v.fill(x as i32, x as i32 + 1, y as i32, y as i32 + 1, zf - 5, zf - 4, a(Metal::Armour));
                v.put(x as i32, y as i32 + 2, zf - 3, a(Metal::Sinew));
            }
            pt = (pt.0 + ang.cos() * seg_len, pt.1 + ang.sin() * seg_len);
            v.fill(pt.0 as i32 - 1, pt.0 as i32 + 1, pt.1 as i32 - 1, pt.1 as i32 + 1, zf - 6, zf - 3, a(Metal::Bone));
        }
    }
    // A mast at the front corner, segmented.
    let mx = l - 6;
    for y in h_front..h_front + rng(31, "mast") {
        v.fill(mx, mx + 1, y, y, zf - 8, zf - 7, a(if (y / 3) % 2 == 0 { Metal::Armour } else { Metal::Dark }));
    }
    // The export pods: charge leaves in pods budding from the rear slope,
    // glowing (lamps, lit with its charge), each on a bone stalk.
    let pods = rng(23, "export_pods").max(1);
    let pr = api(p, "pod_r").max(2);
    for i in 0..pods {
        // (Spaced a pod and a gap apart along the slope, near and far in turn.)
        let px = 3 + pr + i * (2 * pr + 3);
        if px > rear_len + 4 {
            break;
        }
        let py = top_at(px) + pr + 1;
        let pz = if i % 2 == 0 { zf - 5 } else { 6 };
        v.fill(px, px, top_at(px) - 1, py - pr + 1, pz, pz, a(Metal::Bone));
        for dx in -pr..=pr {
            for dy in -pr..=pr {
                for dz in -pr..=pr {
                    if dx * dx + dy * dy + dz * dz <= pr * pr {
                        v.put(px + dx, py + dy, pz + dz, B::Lamp);
                    }
                }
            }
        }
    }
    // The stacks, at the rear corner of the middle section, rising from a
    // tower base; each device named by its silhouette alone: tapered sooted
    // chimneys; two wide waisted cooling towers; a squat ring of bone round a
    // vent; paired horns; no stack, a dark crown. A vent block marks each
    // mouth (drawn by tier each frame).
    let base_h = api(p, "stack_base_h").max(2);
    let pad = api(p, "stack_base_pad").max(1);
    let zc = zf / 2;
    let sx0 = rear_len + 6;
    let deck = h_mid + 1;
    let base = |v: &mut Vox, cx: i32, hw: i32| {
        for y in deck - 1..deck + base_h {
            let w = hw + pad + if y < deck + 2 { 1 } else { 0 };
            v.fill(cx - w, cx + w, y, y, zc - w, zc + w, a(if y == deck + base_h - 1 { Metal::Bone } else { Metal::Armour }));
        }
    };
    let top0 = deck + base_h;
    match tier {
        0 => {
            let n = rng(40, "chimneys").max(1);
            let mut cx = sx0;
            for i in 0..n {
                let w = rng(45 + i as u64, "chimney_w").max(2);
                cx += w + pad + 1;
                base(&mut v, cx, w);
                let tall = rng(41 + i as u64, "chimney_h").max(6);
                for y in 0..tall {
                    // (Tapered: a block narrower every third of its height.)
                    let ww = (w - (2 * y / tall)).max(2);
                    let soot = y > tall - 6 || y % 9 == 8;
                    v.fill(cx - ww, cx + ww, top0 + y, top0 + y, zc - ww, zc + ww, a(if soot { Metal::Dark } else { Metal::Armour }));
                }
                let ww = (w - 1).max(2);
                v.fill(cx - ww + 1, cx + ww - 1, top0 + tall, top0 + tall, zc - ww + 1, zc + ww - 1, B::Vent);
                cx += w + pad + 3;
            }
        }
        1 => {
            let n = api(p, "towers").max(1);
            let tall = api(p, "tower_h").max(6);
            let r0 = ap(p, "tower_r").max(3.0) as f32;
            let waist = ap(p, "tower_waist") as f32;
            let mut cx = sx0;
            for _ in 0..n {
                cx += r0 as i32 + pad;
                base(&mut v, cx, r0 as i32 - 2);
                for y in 0..tall {
                    let t = y as f32 / tall as f32;
                    let rr = (r0 * (1.0 - waist * (std::f32::consts::PI * t.powf(0.8)).sin())) as i32;
                    for dx in -rr..=rr {
                        let dz = ((rr * rr - dx * dx) as f32).sqrt() as i32;
                        v.put(cx + dx, top0 + y, zc + dz, a(if y % 7 == 6 { Metal::Dark } else { Metal::Armour }));
                        v.put(cx + dx, top0 + y, zc - dz, a(Metal::Armour));
                    }
                }
                // (Its mouth: the rim of its top, glowing.)
                let rr = (r0 * (1.0 - waist * (std::f32::consts::PI * 1.0f32).sin())) as i32;
                for dx in -rr..=rr {
                    let dz = ((rr * rr - dx * dx) as f32).sqrt() as i32;
                    v.put(cx + dx, top0 + tall, zc + dz, B::Vent);
                    v.put(cx + dx, top0 + tall, zc - dz, B::Vent);
                }
                cx += r0 as i32 + pad + 4;
            }
        }
        2 => {
            let rr = api(p, "ring_r").max(4);
            let rh = api(p, "ring_h").max(3);
            let th = api(p, "ring_thick").max(1);
            let cx = sx0 + rr + pad;
            base(&mut v, cx, rr - 1);
            for y in 0..rh {
                for dx in -rr..=rr {
                    for dz in -rr..=rr {
                        let d = ((dx * dx + dz * dz) as f32).sqrt();
                        if d <= rr as f32 && d > (rr - th) as f32 {
                            v.put(cx + dx, top0 + y, zc + dz, a(if y % 4 == 3 { Metal::Armour } else { Metal::Bone }));
                        }
                    }
                }
            }
            // The vent: a glowing core standing in the ring, its top over the
            // ring's rim.
            for y in 0..rh + 3 {
                for dx in -3i32..=3 {
                    for dz in -3i32..=3 {
                        if dx * dx + dz * dz <= 9 {
                            v.put(cx + dx, top0 + y, zc + dz, if y >= rh - 2 || dz == 3 { B::Vent } else { a(Metal::Dark) });
                        }
                    }
                }
            }
        }
        3 => {
            let hh = api(p, "horn_h").max(8);
            let hw = api(p, "horn_w").max(2);
            let curve = ap(p, "horn_curve") as f32;
            let cx = sx0 + hw + pad + 8;
            base(&mut v, cx, hw + 6);
            for side in [-1i32, 1] {
                for y in 0..hh {
                    let t = y as f32 / hh as f32;
                    let off = side as f32 * (6.0 + curve * t * t);
                    let w = ((hw as f32) * (1.0 - 0.8 * t)).max(1.0) as i32;
                    let x = cx + off as i32;
                    v.fill(x - w, x + w, top0 + y, top0 + y, zc - w, zc + w, a(if y % 8 == 7 { Metal::Bone } else { Metal::Dark }));
                }
                let x = cx + (side as f32 * (6.0 + curve)) as i32;
                v.put(x, top0 + hh, zc, B::Vent);
            }
            v.fill(cx - 2, cx + 2, top0, top0, zc - 2, zc + 2, B::Vent);
        }
        _ => {
            let cr = api(p, "crown_r").max(4);
            let ch = api(p, "crown_h").max(3);
            let spikes = api(p, "crown_spikes").max(3);
            let cx = sx0 + cr + pad;
            for y in deck - 1..deck + ch {
                v.fill(cx - cr, cx + cr, y, y, zc - cr, zc + cr, a(Metal::Dark));
            }
            for i in 0..spikes {
                let ang = std::f32::consts::TAU * i as f32 / spikes as f32;
                let (sx, sz) = (cx + (ang.cos() * (cr - 1) as f32) as i32, zc + (ang.sin() * (cr - 1) as f32) as i32);
                for y in 0..ch / 2 + 3 {
                    v.put(sx, deck + ch + y, sz, a(if y % 3 == 2 { Metal::Bone } else { Metal::Dark }));
                }
            }
            v.fill(cx - 2, cx + 2, deck + ch, deck + ch, zc - 2, zc + 2, B::Vent);
        }
    }
    v.anchor = (l / 2, 0);
    hollow(&mut v);
    (v, heart_vox(tier, p))
}

/// The heart (the director's Censer, 16 Dec): the largest lit mass on the
/// machine, slung under it in a bone cradle; each device a shape of its own,
/// not just a tint: a barred firebox; a ribbed vessel; a cage of bone rings
/// round a core; nested shells; a black core in a bright rim. Its anchor is
/// the cradle's top.
pub fn heart_vox(tier: u8, p: &Params) -> Vox {
    let a = |m: Metal| B::M(m);
    let mut rv = Vox::default();
    let r = ap(p, "heart_r").max(5.0) as f32;
    let ri = r as i32 + 2;
    let c = ri;
    let put = |rv: &mut Vox, x: i32, y: i32, z: i32, b: B| rv.put(x + c, y + c, z + c, b);
    for x in -ri..=ri {
        for y in -ri..=ri {
            for z in -ri..=ri {
                let (fx, fy, fz) = (x as f32, y as f32, z as f32);
                let d = (fx * fx + fy * fy + fz * fz).sqrt();
                let b = match tier {
                    0 => {
                        // A rounded box (a superellipse), bars down its front.
                        let q = (fx / r).powi(4) + (fy / (r * 0.9)).powi(4) + (fz / (r * 0.8)).powi(4);
                        if q > 1.0 {
                            continue;
                        }
                        if (x + 100) % 4 == 0 { a(Metal::Bone) } else if y.abs() as f32 > r * 0.78 { a(Metal::Dark) } else { B::Vent }
                    }
                    1 => {
                        let q = (fx / (r * 1.1)).powi(2) + (fy / r).powi(2) + (fz / (r * 0.8)).powi(2);
                        if q > 1.0 {
                            continue;
                        }
                        if (y + 100) % 4 == 0 { a(Metal::Bone) } else { B::Vent }
                    }
                    2 => {
                        // The core, and three rings of bone round it.
                        // (The core most of its width; the cage bars a block thick.)
                        let core = d <= r * 0.72;
                        let ring = |u: f32, w: f32| ((u * u + w * w).sqrt() - r * 0.92).abs() < 0.8;
                        let rings = (ring(fx, fy) && fz.abs() < 0.8) || (ring(fx, fz) && fy.abs() < 0.8) || (ring(fy, fz) && (fx - fy * 0.3).abs() < 0.8);
                        if core { B::Vent } else if rings { a(Metal::Bone) } else { continue }
                    }
                    3 => {
                        // Nested shells, each cut with openings, a core inside.
                        // (Two shells split open toward the camera like a seed
                        // pod, the core showing through; their cut edges lit.)
                        let gap = |rr: f32, w: f32| fz > rr * 0.2 && fx.abs() < w;
                        let edge = |rr: f32, w: f32| fz > rr * 0.2 && fx.abs() < w + 1.5;
                        if d <= r * 0.5 {
                            B::Vent
                        } else if (d - r).abs() < 1.0 && !gap(r, r * 0.45) {
                            if edge(r, r * 0.45) { B::Vent } else { a(Metal::Armour) }
                        } else if (d - r * 0.72).abs() < 1.0 && !gap(r * 0.72, r * 0.3) {
                            if edge(r * 0.72, r * 0.3) { B::Vent } else { a(Metal::Bone) }
                        } else {
                            continue;
                        }
                    }
                    _ => {
                        // Luminet's eye (the director, after his 1979 image): a
                        // black hole, a tilted disk round it ragged at its edge,
                        // its approaching side (left) far brighter than its
                        // receding side (Cargo: drawn two steps dimmer), and a
                        // lensed arc of its light over the hole's top.
                        let hole = r * 0.42;
                        let tilt = fy - fz * 0.35;
                        let rr = (fx * fx + fz * fz).sqrt();
                        let ang = fz.atan2(fx);
                        let ragged = r * (0.95 + 0.12 * (unit((((ang + 4.0) * 3.0) as u64) ^ 0xB1AC, 1) as f32 - 0.5));
                        if d <= hole {
                            a(Metal::Dark)
                        } else if tilt.abs() <= 2.5 && rr > hole + 1.0 && rr <= ragged {
                            if fx < 0.0 { B::Vent } else { B::Cargo }
                        } else if fz.abs() < 1.0 && fy > 0.0 && ((fx * fx + fy * fy).sqrt() - (hole + 1.5)).abs() < 1.0 {
                            B::Vent
                        } else {
                            continue;
                        }
                    }
                };
                put(&mut rv, x, y, z, b);
            }
        }
    }
    // The cradle: a bone cup over its top, and the mount the tendons hold.
    let top = match tier {
        0 => (r * 0.9) as i32,
        1 | 3 => r as i32,
        2 => (r * 0.9) as i32 + 1,
        _ => (r * 0.85) as i32 + 1,
    };
    for x in -6..=6 {
        for z in -4..=4 {
            put(&mut rv, x, top + 1, z, a(Metal::Bone));
            if x.abs() >= 5 {
                put(&mut rv, x, top, z, a(Metal::Bone));
            }
        }
    }
    for y in top + 2..top + 4 {
        for x in -2..=2 {
            put(&mut rv, x, y, 0, a(Metal::Armour));
        }
    }
    // (A drip-spike under it.)
    for y in 1..5 {
        put(&mut rv, 0, -(top + y), 0, a(Metal::Bone));
    }
    // Rings and cages need a spine to hang together: a bone rod through the
    // middle, top to bottom.
    for y in -top..=top {
        if !rv.has(c, y + c, c) {
            put(&mut rv, 0, y, 0, a(Metal::Bone));
        }
    }
    rv.anchor = (c, c + top + 3);
    hollow(&mut rv);
    rv
}

/// The hips along its length (model x), rear to front.
pub fn acc_hips(p: &Params) -> [i32; 4] {
    let l = api(p, "length").max(60);
    let (inset, gap) = (api(p, "hip_inset"), api(p, "hip_gap"));
    [inset, inset + gap, l - inset - gap, l - inset]
}

/// Bake both models at the seven turns.
pub fn acc_model(dseed: u64, tier: u8, p: &Params) -> AccModel {
    let (v, rv) = acc_vox(dseed, tier, p);
    let bake = |m: &Vox| -> Vec<Pic> {
        (-3..=3).map(|k| {
            let (cells, socks) = vox_turn(m, k, dseed);
            Pic { cells: cells.into_iter().map(|c| (c.0, c.1, c.2, c.3, c.4, c.5)).collect(), socks }
        }).collect()
    };
    // (The heart face on at every turn: turned in whole columns, as a box is,
    // a round organ grows a flank lobe beside it, the director's "fish".)
    let face = {
        let (cells, socks) = vox_turn(&rv, 0, dseed);
        Pic { cells: cells.into_iter().map(|c| (c.0, c.1, c.2, c.3, c.4, c.5)).collect(), socks }
    };
    let reactor = (0..7).map(|_| Pic { cells: face.cells.clone(), socks: face.socks.clone() }).collect();
    AccModel { chassis: bake(&v), reactor, vox: v, rvox: rv }
}

/// The baked models, by (body seed, design, tier) and the numbers'
/// generation (made once each; a change of numbers makes them afresh, as the
/// haulers' are).
#[allow(clippy::type_complexity)]
static MODELS: std::sync::LazyLock<std::sync::Mutex<HashMap<(u64, usize, u8, u64), std::sync::Arc<AccModel>>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

/// Design `k` (taken among the variants) of body seed `seed` at tier `tier`.
pub fn model_for(seed: u64, k: usize, tier: u8) -> std::sync::Arc<AccModel> {
    let p = machines::params();
    let k = k % api(&p, "variants").max(1) as usize;
    let key = (seed, k, tier, p.generation);
    let mut m = MODELS.lock().unwrap();
    if let Some(x) = m.get(&key) {
        return x.clone();
    }
    m.retain(|kk, _| kk.3 == p.generation);
    let x = std::sync::Arc::new(acc_model(acc_design_seed(seed, k), tier, &p));
    m.insert(key, x.clone());
    x
}

/// Its picture's height (m) for framing: chassis, deck and stacks, and the
/// legs' rise above it.
#[allow(dead_code)]
pub const H: usize = 150;

/// Its heartbeat at time `t` (0 to 1): the tier sets tempo and character
/// (the cinematic critic: a ragged cough, slow and steady, a hard pinch,
/// staccato, a long pull and a release). Always smooth.
pub fn beat(tier: u8, t: f64, id: u32) -> f32 {
    let off = unit(id as u64, 77) * 10.0;
    let t = t + off;
    let b = match tier {
        0 => {
            let period = 6.5;
            let k = (t / period).floor();
            let ph = t - k * period + (unit(k as u64, 5) - 0.5) * 1.5;
            let main = if ph < 0.4 { smooth(ph / 0.4) } else { (-(ph - 0.4) / 1.4).exp() };
            let ph2 = ph - 1.6;
            let second = if unit(k as u64, 6) > 0.5 && ph2 > 0.0 { 0.5 * if ph2 < 0.3 { smooth(ph2 / 0.3) } else { (-(ph2 - 0.3) / 0.8).exp() } } else { 0.0 };
            (main + second).min(1.0)
        }
        1 => 0.5 + 0.5 * (t * std::f64::consts::TAU / 8.0).sin(),
        2 => {
            let ph = (t / 2.2).fract();
            (-((ph - 0.12) / 0.07).powi(2)).exp() * 0.9 + 0.1 * (1.0 - ph)
        }
        3 => {
            let ph = (t / 1.1).fract();
            (-((ph - 0.1) / 0.05).powi(2)).exp()
        }
        _ => {
            let ph = (t / 10.0).fract();
            if ph < 0.8 { (ph / 0.8).powi(2) } else { 1.0 - smooth((ph - 0.8) / 0.2) }
        }
    };
    b.clamp(0.0, 1.0) as f32
}

/// Where it is at game time `now`: its chassis's anchor (the middle of its
/// belly, world m), the angle of its length (the way its front points when
/// facing +1), which way it faces, its feet, how folded (at landfall), a foot
/// just planted, and its reactor's swing (radians).
pub struct Pose {
    pub mid: (f64, f64),
    pub angle: f64,
    pub facing: f32,
    pub feet: [(f64, f64); 4],
    pub folded: f32,
    pub planted: Option<((f64, f64), f64)>,
    pub swing: f64,
    /// The heart's flare at the bottom of its swing (0 to 1).
    pub flare: f32,
}

pub fn pose(a: &dft_sim::swarm::AccView, now: f64) -> Pose {
    let pp = machines::params();
    let (lift_m, drop_m, roll_m, ride_m) = (ap(&pp, "lift"), ap(&pp, "drop"), ap(&pp, "roll"), ap(&pp, "ride"));
    let hold = ap(&pp, "hold").clamp(0.0, 0.8);
    let (settle_s, recover_s, rebound) = (ap(&pp, "settle_s").max(0.05), ap(&pp, "recover_s").max(0.1), ap(&pp, "rebound"));
    let (heart_swing, period, decay, idle) = (ap(&pp, "heart_swing"), ap(&pp, "heart_period").max(1.0), ap(&pp, "heart_decay").max(0.5), ap(&pp, "swing"));
    let at = |ang: f64, r: f64| (ang.cos() * r, ang.sin() * r);
    let mut fa = a.foot_a;
    let mut fr = a.foot_r;
    let mut lift = [0.0f64; 4];
    let mut body_a = a.a;
    let mut sink = 0.0;
    let mut planted = None;
    let mut sway = 0.0;
    let mut heart = 0.0;
    let mut flare = 0.0f32;
    if let Some((leg, from, to, to_r, b0, b1, t0, t1)) = a.stride {
        let p = ((now - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
        // (A pause, the foot lifted slowly and set down fast; as it lands the
        // hull drops and rolls, then rises through the next stride's start:
        // a walking dragline's lift, swing and heavy settle.)
        let pm = ((p - hold) / (1.0 - hold)).clamp(0.0, 1.0);
        let q = pm.powf(1.8);
        let l = leg as usize;
        fa[l] = from + (to - from) * q;
        fr[l] = a.foot_r[l] + (to_r - a.foot_r[l]) * q;
        lift[l] = lift_m * (std::f64::consts::PI * pm.powf(0.7)).sin().max(0.0);
        body_a = b0 + (b1 - b0) * smooth(pm);
        // (In seconds, whatever the stride's length: the hull falls in the
        // last settle_s as the foot lands, kicks back a little, and rises
        // again over recover_s after the last foot landed, the stride's
        // start: the cinematic critic, 16 Dec.)
        let (since, left) = (now - t0, t1 - now);
        let land = if left < settle_s { smooth(1.0 - left / settle_s) } else { 0.0 };
        let after = if since < recover_s { 1.0 - smooth(since / recover_s) } else { 0.0 };
        let bounce = if since < 0.6 { rebound * (std::f64::consts::PI * since / 0.6).sin() } else { 0.0 };
        let drop = land.max(after) - bounce;
        sink = drop_m * drop;
        sway = roll_m * drop * (to - from).signum();
        // The heart: a censer on its chains, kicked as each foot lands and
        // swinging on, dying away over several swings; it flares at the
        // bottom of each swing, where it moves fastest.
        let k = (-since / decay).exp();
        let ph = std::f64::consts::TAU * since / period;
        heart = heart_swing * k * ph.sin() * (to - from).signum();
        flare = (k * ph.cos().abs().powi(8)) as f32;
        if now >= t1 - 0.8 && now <= t1 + 0.2 {
            planted = Some((at(to, to_r), now - (t1 - 0.8)));
        }
    }
    let feet: [(f64, f64); 4] = std::array::from_fn(|i| at(fa[i], fr[i] + lift[i]));
    let rear = ((feet[0].0 + feet[1].0) / 2.0, (feet[0].1 + feet[1].1) / 2.0);
    let front = ((feet[2].0 + feet[3].0) / 2.0, (feet[2].1 + feet[3].1) / 2.0);
    // (Its length pointed clockwise round the body, so its up is away from
    // the body's centre.)
    let angle = (rear.1 - front.1).atan2(rear.0 - front.0) + sway;
    let ground = fr.iter().sum::<f64>() / 4.0;
    let breath = beat(a.tier, now, a.id) as f64;
    let mut r = ground + ride_m - sink + breath * 0.8;
    let mut folded = 0.0f32;
    if now < a.landed {
        // Carried down from the mother swarm, legs folded, at landfall.
        let t = ((now - a.dropped) / (a.landed - a.dropped).max(1e-3)).clamp(0.0, 1.0);
        let high = a.mother_r - 30.0;
        r = high + (r - high) * smooth(t);
        folded = (1.0 - ((t - 0.8) / 0.2).clamp(0.0, 1.0)) as f32;
    } else if now < a.landed + 1.5 {
        r -= 3.0 * (std::f64::consts::PI * (now - a.landed) / 1.5).sin();
    }
    let swing = heart + idle * (now * 0.6 + a.id as f64).sin();
    Pose { mid: at(body_a, r), angle, facing: -a.facing, feet, folded, planted, swing, flare }
}

/// Draw it: far legs, the reactor slung under it, the chassis, near legs,
/// its couriers. Lights into `lights` (world x, y, reach, colour 0-255,
/// intensity); what to pour into `puffs`. Returns the blocks drawn.
#[allow(clippy::too_many_arguments)]
pub fn draw(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, a: &dft_sim::swarm::AccView, seed: u64, yaw: Option<i32>, now: f64, real_t: f64, lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, lights: &mut Vec<(f64, f64, f64, [f32; 3], f32)>, puffs: &mut Puffs) -> usize {
    let p = pose(a, now);
    let pp = machines::params();
    let m = model_for(seed, a.id as usize, a.tier);
    let yi = (yaw.unwrap_or_else(|| api(&pp, "yaw")).clamp(-3, 3) + 3) as usize;
    let (thigh, shin, pier) = (ap(&pp, "thigh") as f32, ap(&pp, "shin") as f32, ap(&pp, "pier").max(0.0) as f32);
    let (thigh_w, knee_w, shin_w) = (ap(&pp, "thigh_w") as f32, ap(&pp, "knee_w") as f32, ap(&pp, "shin_w") as f32);
    let (pier_w, foot_w) = (ap(&pp, "pier_w") as f32, ap(&pp, "foot_w") as f32);
    let (swell_every, swell) = (ap(&pp, "swell_every") as f32, ap(&pp, "swell") as f32);
    let joint_r = api(&pp, "joint_r").max(1);
    let pic = &m.chassis[yi];
    let rpic = &m.reactor[yi];
    let f = p.facing;
    let (ca, sa) = (p.angle.cos(), p.angle.sin());
    let up = (p.mid.0 / p.mid.0.hypot(p.mid.1).max(1.0), p.mid.1 / p.mid.0.hypot(p.mid.1).max(1.0));
    // Picture (x, y) to the chassis frame (mirrored facing the other way) and
    // to the world.
    let lx = |x: f32| if f < 0.0 { -x - 1.0 } else { x };
    let to_world = |x: f32, y: f32| -> (f64, f64) {
        let (u, w) = (lx(x) as f64 + 0.5, y as f64 + 0.5);
        (p.mid.0 + u * ca - w * sa, p.mid.1 + u * sa + w * ca)
    };
    let beat_v = beat(a.tier, now, a.id);
    let fill = eased_charge(a.id, a.charge.max(if a.burning { 0.1 } else { 0.0 }), real_t);
    let mid_s = to_screen(p.mid.0, p.mid.1);
    let mut quads = 0;
    // Its legs: hips on the chassis (near: feet 0 and 2; far: 1 and 3), the
    // thigh rising to a knee above it, the long shin down to the foot.
    let socks = &pic.socks;
    let hip_of = |leg: usize| -> (f64, f64) {
        let order: Vec<usize> = (0..4).collect();
        let hi = if f > 0.0 { 3 - order[leg] } else { order[leg] };
        let near = leg % 2 == 0;
        let s = socks.iter().filter(|s| s.3 == near).nth(hi.min(1) + if hi >= 2 { 0 } else { 0 }).copied();
        // (The sockets come in hip order, near and far each: pick by x.)
        let mut mine: Vec<(f32, f32, f32, bool)> = socks.iter().filter(|s| s.3 == near).copied().collect();
        mine.sort_by(|a, b| a.0.total_cmp(&b.0));
        let pick = mine.get(hi.min(mine.len().saturating_sub(1))).copied().or(s).unwrap_or((0.0, 6.0, 0.0, near));
        to_world(pick.0, pick.1)
    };
    let draw_leg = |ras: &mut Raster, leg: usize| {
        let far = leg % 2 == 1;
        let shade = if far { -2 } else { -1 };
        let hip = hip_of(leg);
        let foot = if p.folded > 0.0 {
            let tucked = (hip.0 - up.0 * 14.0, hip.1 - up.1 * 14.0);
            let wgt = p.folded as f64;
            (p.feet[leg].0 * (1.0 - wgt) + tucked.0 * wgt, p.feet[leg].1 * (1.0 - wgt) + tucked.1 * wgt)
        } else {
            p.feet[leg]
        };
        let rel = |q: (f64, f64)| ((q.0 - p.mid.0) as f32, (q.1 - p.mid.1) as f32);
        let (hx, hy) = rel(hip);
        let (fx, fy) = rel(foot);
        // The pier stands straight up from the foot to the ankle; the thigh
        // and shin bend at a knee high over the roof (a buttress's arch).
        let pier_now = pier * (1.0 - p.folded);
        let (ax, ay) = (fx + up.0 as f32 * pier_now, fy + up.1 as f32 * pier_now);
        let (dx, dy) = (ax - hx, ay - hy);
        let dist = dx.hypot(dy).max(1e-3);
        let d = dist.min(thigh + shin - 0.5).max((shin - thigh).abs() + 0.5);
        let a1 = (thigh * thigh + d * d - shin * shin) / (2.0 * d);
        let hgt = (thigh * thigh - a1 * a1).max(0.0).sqrt();
        let (ux, uy) = (dx / dist, dy / dist);
        let (nx, ny) = (-uy, ux);
        let s = if nx * up.0 as f32 + ny * up.1 as f32 > 0.0 { 1.0 } else { -1.0 };
        let knee = (hx + ux * a1 + nx * hgt * s, hy + uy * a1 + ny * hgt * s);
        // A segment, thick at its upper end and tapering, swelling every so
        // often (no long plain bar), armour bands, a lit upper edge.
        let seg = |ras: &mut Raster, a0: (f32, f32), a1: (f32, f32), w0: f32, w1: f32, salt: u64| {
            let len = (a1.0 - a0.0).hypot(a1.1 - a0.1).max(1e-3);
            let nn = len.ceil() as i32;
            let (px, py) = (-(a1.1 - a0.1) / len, (a1.0 - a0.0) / len);
            for i in 0..=nn {
                let t = i as f32 / nn as f32;
                let (cx, cy) = (a0.0 + (a1.0 - a0.0) * t, a0.1 + (a1.1 - a0.1) * t);
                let along = i as f32;
                let swelling = swell_every > 1.0 && (along % swell_every) < 3.0 && along > 4.0 && along < len - 4.0;
                let wdt = w0 + (w1 - w0) * t + if swelling { swell } else { 0.0 };
                let kk = (wdt / 2.0).ceil() as i32;
                let band = i % 6 == 0 || (swelling && (along % swell_every) < 1.0);
                for j in -kk..=kk {
                    let o = j as f32 * (wdt / (2.0 * kk.max(1) as f32));
                    let g = unit(salt << 20 ^ (leg as u64) << 16 ^ (i as u64) << 5 ^ (j + 16) as u64, 0x1E6) as f32;
                    let c = if band { Metal::Dark.rgb(g) } else if swelling { Metal::Bone.lit(g, shade) } else if j == kk - 1 { Metal::Light.lit(g, shade) } else if j == -kk { Metal::Armour.lit(g, shade - 1) } else { Metal::Armour.lit(g, shade) };
                    ras.put((cx + px * o).floor(), (cy + py * o).floor(), lin(c));
                }
            }
        };
        seg(ras, (hx, hy), knee, thigh_w, knee_w, 1);
        seg(ras, knee, (ax, ay), knee_w * 0.9, shin_w, 2);
        if pier_now > 1.0 {
            seg(ras, (ax, ay), (fx, fy), pier_w, foot_w, 3);
        }
        // Joint housings at hip, knee and ankle; a sinew cable hip to shin.
        for &(jx, jy, r) in &[(hx, hy, joint_r), (knee.0, knee.1, joint_r), (ax, ay, (joint_r - 1).max(1))] {
            for j in -r..=r {
                for k in -r..=r {
                    let rr = j * j + k * k;
                    if rr <= r * r {
                        let c = if rr <= 2 { Metal::Dark.rgb(0.2) } else { Metal::Bone.lit(0.5, shade + if k > 0 { 1 } else { 0 }) };
                        ras.put((jx + j as f32).floor(), (jy + k as f32).floor(), lin(c));
                    }
                }
            }
        }
        let mid_shin = (knee.0 + (ax - knee.0) * 0.4, knee.1 + (ay - knee.1) * 0.4);
        for i in 0..=40 {
            let t = i as f32 / 40.0;
            let sag = 6.0 * (std::f32::consts::PI * t).sin();
            let (x, y) = (hx + (mid_shin.0 - hx) * t - up.0 as f32 * sag, hy + (mid_shin.1 - hy) * t - up.1 as f32 * sag);
            ras.put(x.floor(), y.floor(), lin(Metal::Sinew.lit(0.4, shade)));
        }
        // The foot: the pier's splayed base, with claws.
        let side = (up.1 as f32, -up.0 as f32);
        let fw = (foot_w / 2.0).ceil() as i32;
        for &j in &[-fw - 1, 0, fw + 1] {
            let (x, y) = (fx + side.0 * j as f32, fy + side.1 * j as f32);
            ras.put(x.floor(), y.floor(), lin(Metal::Bone.lit(0.6, shade)));
        }
    };
    // (All four behind the hull, the far pair first: the legs rise over the
    // roof and stand clear below the belly, never across its face.)
    let mut ras = Raster::new(scr, mid_s, 0.0);
    for leg in [1usize, 3] {
        draw_leg(&mut ras, leg);
    }
    quads += ras.flush(pos, col);
    let mut ras = Raster::new(scr, mid_s, 0.0);
    for leg in [0usize, 2] {
        draw_leg(&mut ras, leg);
    }
    quads += ras.flush(pos, col);
    // The reactor, slung under the chassis on tendons, swinging; its seams
    // glowing with the device (the heart).
    let hang = ap(&pp, "heart_hang");
    let rtop = (p.mid.0 - up.0 * hang, p.mid.1 - up.1 * hang);
    let ra = p.angle + p.swing;
    let mut ras = Raster::new(scr, to_screen(rtop.0, rtop.1), ra as f32);
    let glow = |q: f64| tier_glow(a.tier, q);
    // (The heart is the lightest value on the machine: its glow near the
    // palette's bright end, brighter with its charge and its beat.)
    let heart_q = match a.tier {
        0 => 0.32 - 0.14 * beat_v as f64 * fill as f64,
        1 => 0.3 - 0.12 * beat_v as f64,
        2 => 0.22 - 0.15 * beat_v as f64,
        3 => 0.3 - 0.25 * beat_v as f64,
        _ => 0.12,
    } + 0.3 * (1.0 - fill as f64) - 0.25 * p.flare as f64;
    for &(x, y, b, _hi, step, g) in &rpic.cells {
        let c = match b {
            B::M(Metal::Bone) if p.flare as f64 > 0.25 + 0.5 * unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, 0xC2A) => Metal::Bone.lit(g, step as i32 + 1),
            B::M(mm) => mm.lit(g, step as i32),
            B::Cargo => {
                let d = unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, 0x4EB) - 0.5;
                glow((heart_q + 0.3 + d * 0.15).clamp(0.0, 1.0))
            }
            B::Vent => {
                // (Ordered dither across a palette step: as its brightness
                // moves, its blocks change one by one, never all at once;
                // always on the palette.)
                let d = unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, 0x4EA) - 0.5;
                glow((heart_q + d * 0.15).clamp(0.0, 1.0))
            }
            _ => Metal::Dark.rgb(0.2),
        };
        ras.put(lx(x as f32), y as f32, lin(c));
    }
    quads += ras.flush(pos, col);
    // Its tendons, chassis to reactor.
    let mut ras = Raster::new(scr, mid_s, 0.0);
    let nt = api(&pp, "tendons").max(1);
    let half = (ap(&pp, "heart_r") as f32 * 1.4).max(2.0);
    let (rca, rsa) = (ra.cos(), ra.sin());
    for k in (0..nt).map(|i| if nt == 1 { 0.0 } else { -half + 2.0 * half * i as f32 / (nt - 1) as f32 }) {
        let top = to_world(k, -2.0);
        // (To the cradle's rim, which swings with the heart.)
        let off = (k * 0.3).clamp(-6.0, 6.0) as f64;
        let rr = (rtop.0 + rca * off, rtop.1 + rsa * off);
        let n = 24;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let sag = 3.0 * (std::f64::consts::PI * t).sin() * if k < 0.0 { -1.0 } else { 1.0 };
            let (x, y) = (top.0 + (rr.0 - top.0) * t + ca * sag, top.1 + (rr.1 - top.1) * t + sa * sag);
            ras.put(((x - p.mid.0) as f32).floor(), ((y - p.mid.1) as f32).floor(), lin(Metal::Bone.lit(0.5, 0)));
            ras.put(((x - p.mid.0) as f32).floor() + 1.0, ((y - p.mid.1) as f32).floor(), lin(Metal::Light.lit(0.3, 0)));
        }
    }
    quads += ras.flush(pos, col);
    // The chassis, its live blocks lit: the receiving bay's hold showing the
    // fuel, the export racks lit with its charge from the bottom up, the eyes
    // scanning, the stacks' mouths and bands by tier.
    let mut lamps: Vec<i32> = pic.cells.iter().filter(|c| matches!(c.2, B::Lamp)).map(|c| c.1).collect();
    lamps.sort_unstable();
    let lit_to = lamps.get(((fill * lamps.len() as f32) as usize).min(lamps.len().saturating_sub(1))).copied().unwrap_or(i32::MIN);
    let n_hold = pic.cells.iter().filter(|c| matches!(c.2, B::Hold)).count().max(1);
    let mut ras = Raster::new(scr, mid_s, p.angle as f32);
    let mut vents: Vec<(i32, i32)> = Vec::new();
    for &(x, y, b, hi, step, g) in &pic.cells {
        let c = match b {
            B::M(mm) => mm.lit(g, step as i32),
            B::Hold => {
                if hi >= 0 && (hi as f32) < a.hopper * n_hold as f32 {
                    let gg = unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, 0x0E) as f32;
                    [0.5 + 0.1 * gg, 0.39 + 0.08 * gg, 0.27 + 0.05 * gg]
                } else {
                    Metal::Dark.rgb(0.05)
                }
            }
            B::Lamp => {
                if fill > 0.02 && y <= lit_to {
                    let dith = if unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, 0x77) > 0.5 { 0.85 } else { 1.0 };
                    [lc[0] * lamp * dith, lc[1] * lamp * dith, lc[2] * lamp * dith]
                } else {
                    Metal::Dark.rgb(0.2)
                }
            }
            B::Eye => {
                let scan = (0.55 + 0.45 * ((real_t * 0.6 - x as f64 * 0.3).sin() as f32)).max(0.2);
                [lc[0] * lamp * scan, lc[1] * lamp * scan, lc[2] * lamp * scan]
            }
            B::Vent => {
                vents.push((x, y));
                match a.tier {
                    0 => if a.burning { FIRE.at(0.4 + 0.15 * (1.0 - beat_v as f64)) } else { Metal::Dark.rgb(0.05) },
                    1 => ION.at(0.5 + 0.2 * (1.0 - beat_v as f64)),
                    2 => PLASMA.at(0.3 + 0.3 * (1.0 - beat_v as f64)),
                    3 => PLASMA.at(0.25 + 0.4 * (1.0 - beat_v as f64)),
                    _ => Metal::Dark.rgb(0.0),
                }
            }
            _ => Metal::Dark.rgb(0.2),
        };
        ras.put(lx(x as f32), y as f32, lin(c));
    }
    quads += ras.flush(pos, col);
    // Lights: the reactor's glow under it, in the tier's colour; the stacks.
    let lcol = tier_glow(a.tier, 0.35);
    let lcol = [lcol[0] * 255.0, lcol[1] * 255.0, lcol[2] * 255.0];
    let hr = ap(&pp, "heart_r");
    let hc = (rtop.0 - up.0 * (hr + 4.0), rtop.1 - up.1 * (hr + 4.0));
    let li = if a.tier >= 4 { 0.25 } else { 0.55 + 0.6 * fill * (0.7 + 0.3 * beat_v) };
    lights.push((hc.0, hc.1, 120.0, lcol, li));
    // A pool of its light on the ground under it (the ground itself lit),
    // sliding with its swing, brightest at the bottom of each swing.
    let ride = ap(&pp, "ride");
    let ground = (p.mid.0 - up.0 * ride, p.mid.1 - up.1 * ride);
    let slide = (ride - hang) * p.swing;
    let gpool = (ground.0 + ca * slide * f as f64, ground.1 + sa * slide * f as f64);
    lights.push((gpool.0, gpool.1, 35.0, lcol, li * (0.5 + 0.9 * p.flare)));
    // (Its light on the belly over it and the legs' inner faces.)
    for &k in &[-45.0f32, 0.0, 45.0] {
        let b = to_world(k, -1.0);
        lights.push((b.0, b.1, 45.0, lcol, li * 0.45));
    }
    // Smoke from the stacks' mouths (the top vent block of each stack):
    // furnace soot chuffing with the beat, now and then a black belch;
    // fission steam; the later devices barely a breath.
    let mut tops: Vec<(i32, i32)> = Vec::new();
    for &(x, y) in &vents {
        match tops.iter_mut().find(|t| (t.0 - x).abs() <= 6) {
            Some(t) => {
                if y > t.1 {
                    *t = (x, y);
                }
            }
            None => tops.push((x, y)),
        }
    }
    if a.burning || a.tier > 0 {
        let belch = unit((now / 20.0).floor() as u64, a.id as u64) > 0.8 && (now / 20.0).fract() < 0.15;
        for &(x, y) in &tops {
            let (wx, wy) = to_world(x as f32, y as f32 + 1.0);
            match a.tier {
                0 => {
                    lights.push((wx, wy, 30.0, [255.0, 150.0, 70.0], 0.4 + 0.4 * beat_v));
                    puffs.smoke.push((wx, wy, -(f as f64) * 1.5, (0.2 + 0.45 * beat_v) * if belch { 2.0 } else { 1.0 }, if belch { 1.0 } else { 0.9 }, false));
                }
                1 => puffs.smoke.push((wx, wy, -(f as f64) * 1.0, 0.4 + 0.3 * beat_v, 0.0, true)),
                2 => puffs.smoke.push((wx, wy, -(f as f64) * 1.0, 0.12 + 0.1 * beat_v, 0.0, true)),
                3 => puffs.smoke.push((wx, wy, -(f as f64) * 1.0, 0.05, 0.0, true)),
                _ => {}
            }
        }
    }
    if let Some((at, _)) = p.planted {
        puffs.dust.push((at.0, at.1, 14.0));
    }
    // Couriers: fuel down into the receiving bay in jittered, winding lanes,
    // milling a moment before they go in; cells up from the export bay on a
    // lane of their own, glowing, with a spark trail.
    let bay = |kind: B| -> (f64, f64) {
        let cells: Vec<&(i32, i32, B, i32, i8, f32)> = pic.cells.iter().filter(|c| c.2 == kind).collect();
        if cells.is_empty() {
            return to_world(0.0, 40.0);
        }
        let x = cells.iter().map(|c| c.0 as f32).sum::<f32>() / cells.len() as f32;
        let y = cells.iter().map(|c| c.1).max().unwrap_or(30) as f32 + 2.0;
        to_world(x, y)
    };
    let intake = bay(B::Hold);
    let export = bay(B::Lamp);
    let side_dir = (-up.1, up.0);
    let mut n = 0;
    for (k, &(goes_up, t0, t1, _el)) in a.trips.iter().enumerate() {
        if n > 160 {
            break;
        }
        let low = if goes_up { export } else { intake };
        let lane = (if goes_up { 1.0 } else { -1.0 }) * (14.0 + 10.0 * unit(k as u64, 3));
        let high = (up.0 * a.mother_r + side_dir.0 * lane * 3.0, up.1 * a.mother_r + side_dir.1 * lane * 3.0);
        for i in 0..6u64 {
            let lag = i as f64 * 0.045 + unit(k as u64 * 13 + i, 7) * 0.05;
            let mut s = ((now - t0) / (t1 - t0).max(1e-3) - lag).clamp(0.0, 1.0);
            if s <= 0.0 || s >= 1.0 {
                continue;
            }
            if !goes_up {
                s = 1.0 - s;
            }
            let e = smooth(s);
            let (x, y) = (low.0 + (high.0 - low.0) * e, low.1 + (high.1 - low.1) * e);
            let jitter = 4.0 * unit(k as u64 * 7 + i, 9) - 2.0;
            let wind = (s * std::f64::consts::PI).sin() * (lane + jitter) * (now * 0.7 + k as f64 * 1.3 + i as f64 * 0.6).sin();
            let (mut wx, mut wy) = (x + side_dir.0 * wind, y + side_dir.1 * wind);
            if !goes_up && s < 0.08 {
                let ang = now * 2.0 + i as f64 * 1.1;
                wx += ang.cos() * 5.0;
                wy += ang.sin() * 3.0;
            }
            let sp = to_screen(wx, wy);
            let dir = if goes_up { (up.0 as f32, up.1 as f32) } else { (-up.0 as f32, -up.1 as f32) };
            crate::machines::draw_courier(scr, sp, (k * 7 + i as usize) as u32 ^ 0xACC, dir, lc, lamp, pos, col);
            let mut r2 = Raster::new(scr, sp, 0.0);
            if goes_up {
                let c = lin([lc[0] * 1.4, lc[1] * 1.4, lc[2] * 1.4]);
                for (ux, uy) in [(0.0f32, -1.0f32), (1.0, -1.0), (0.0, -2.0), (1.0, -2.0), (0.0, -3.0), (1.0, -3.0)] {
                    r2.put(ux - 0.5, uy, c);
                }
                r2.put(-0.5 - dir.0 * 2.0, -2.0 - dir.1 * 2.0, lin([lc[0] * 0.6, lc[1] * 0.6, lc[2] * 0.6]));
            } else {
                for (ux, uy) in [(0.0f32, -1.0f32), (1.0, -1.0), (0.0, -2.0), (1.0, -2.0)] {
                    let g = unit((k as u64) << 8 ^ i ^ (ux as u64) << 3 ^ (uy.abs() as u64), 0x0E) as f32;
                    r2.put(ux - 0.5, uy, lin([0.52 + 0.1 * g, 0.4 + 0.08 * g, 0.27 + 0.05 * g]));
                }
            }
            quads += r2.flush(pos, col);
            n += 1;
        }
    }
    // Carried down at landfall: a knot of couriers round it.
    if p.folded > 0.0 || now < a.landed {
        for i in 0..60u64 {
            let ang = now * 0.5 + i as f64 * 0.37;
            let rr = 90.0 + 30.0 * unit(i, 41);
            let (wx, wy) = (p.mid.0 + ang.cos() * rr, p.mid.1 + 20.0 * up.1 + ang.sin() * rr * 0.4);
            crate::machines::draw_courier(scr, to_screen(wx, wy), i as u32 ^ 0xD20, (ang.cos() as f32, ang.sin() as f32), lc, lamp, pos, col);
        }
    }
    quads
}

/// The charge shown, eased toward the simulation's over about 2 s (a cell
/// leaving never drops the glow in one frame: the art critic).
fn eased_charge(id: u32, target: f32, t: f64) -> f32 {
    static SHOWN: std::sync::LazyLock<std::sync::Mutex<HashMap<u32, (f32, f64)>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    let mut m = SHOWN.lock().unwrap();
    let e = m.entry(id).or_insert((target, t));
    let dt = (t - e.1).clamp(0.0, 1.0) as f32;
    e.0 += (target - e.0) * (dt / 2.0).min(1.0);
    e.1 = t;
    e.0
}

/// What the caller pours for it this frame: smoke from a stack (x, y, drift,
/// amount, soot share 0-1, steam?), dust where a foot lands (x, y, size).
pub struct Puffs {
    pub smoke: Vec<(f64, f64, f64, f32, f32, bool)>,
    pub dust: Vec<(f64, f64, f32)>,
}

/// The tier's light colour (0-255) and palette step for its glow.
pub fn tier_glow(tier: u8, q: f64) -> [f32; 3] {
    match tier {
        0 => FIRE.at(q),
        1 => ION.at(q),
        2 => PLASMA.at(q),
        3 => PLASMA.at(q * 0.8),
        _ => FIRE.at(q * 0.6),
    }
}

/// An energy storage ship's size (m): length, height.
pub const SW: usize = 64;
pub const SH: usize = 26;

/// An energy storage ship (the director's honeypot ant, 16 Dec: hard back
/// plates that overlap when it is empty and spread apart on a stretched,
/// glowing membrane as it fills, so the lit share is its charge, readable at
/// any zoom). Block models at FILL_STATES fills, each baked face on; a prow
/// with eyes; a light rim along its back keeps an empty one visible against
/// space.
pub const FILL_STATES: usize = 9;
pub struct ShipModel {
    #[allow(dead_code)]
    pub vox: Vox,
    /// Its pictures from empty to full.
    pub pics: Vec<Pic>,
}

/// The ship from `seed` at fill `f` (0 to 1): a teardrop, fattest in its
/// rear third, tapering to a tip at the rear (its plates shrinking to it:
/// the abdomen is its tail); empty, its dark plates overlap, each with a lit
/// lip and a shadow under it; filling, they spread and draw back to its back
/// and belly, small islands on a glowing membrane, which is most of it full;
/// a highlight high on the swell (the director's answers, 16 Dec).
pub fn ship_vox_at(seed: u64, f: f32) -> Vox {
    let mut v = Vox::default();
    let n = 6 + (4.0 * unit(seed, 1)) as i32; // 6 to 9 plates
    let pw = 5.0f32;
    let spacing = pw * (0.8 + 0.8 * f);
    let body = n as f32 * spacing + 6.0;
    let girth = 0.6 + 0.4 * f;
    let (hx, hy, hz) = (body / 2.0, 12.0 * girth, 9.5 * girth);
    let x0 = -(body / 2.0).ceil() as i32 - 1;
    // How much of each plate's height it still covers: all of it empty, a
    // band at the back and the belly full.
    let cover = 1.0 - 0.72 * f;
    for x in x0..=-x0 {
        for y in -(hy.ceil() as i32) - 1..=(hy.ceil() as i32) + 1 {
            for z in -(hz.ceil() as i32)..=(hz.ceil() as i32) {
                let (fx, fy, fz) = (x as f32 + 0.5, y as f32, z as f32);
                let u = fx / hx;
                // (Fattest a third from the rear, tapering to a tip behind and
                // narrowing toward the prow.)
                let prof = if u < -0.33 { 1.0 - ((-u - 0.33) / 0.67).powf(1.6) } else { 1.0 - 0.45 * ((u + 0.33) / 1.33).powi(2) };
                let w = fy / (hy * prof.max(0.08));
                let q = fz / (hz * prof.max(0.08));
                if u * u * 0.15 + w * w + q * q > 1.0 || u.abs() > 1.0 {
                    continue;
                }
                let s = (fx + body / 2.0 - 3.0) / spacing;
                let k = s.floor();
                let into = (s - k) * spacing;
                let on = k >= 0.0 && (k as i32) < n;
                // (Plates cover their band's back and belly; the rear two
                // shrink toward the tip.)
                let rear = on && (k as i32) < 2;
                let pwk = if rear { pw * (0.55 + 0.25 * k) } else { pw };
                let wn = w.abs();
                let plate = on && into < pwk && (wn > 1.0 - cover || f < 0.05);
                let b = if !on {
                    B::M(Metal::Dark)
                } else if plate {
                    // (Its rear edge a lit lip; the column behind it in its
                    // shadow, while they still overlap.)
                    if into < 1.0 && f < 0.5 { B::M(if w > 0.0 { Metal::Light } else { Metal::Armour }) } else { B::M(Metal::Dark) }
                } else if into < pwk + 1.0 && f < 0.5 {
                    B::M(Metal::Sinew)
                } else {
                    B::Lamp
                };
                v.put(x, y, z, b);
            }
        }
    }
    // The light rim along its back: the top block of each column, where
    // it is not membrane.
    for x in x0..=-x0 {
        if let Some(y) = (-24..=24).rev().find(|&y| v.has(x, y, 0)) {
            if v.cells.get(&(x, y, 0)) != Some(&B::Lamp) {
                v.put(x, y, 0, B::M(Metal::Light));
            }
        }
    }
    // A highlight high on the swell, once it is swelling.
    if f > 0.4 {
        let hxx = (-body * 0.15) as i32;
        for (dx, dy) in [(0, 0), (1, 0), (0, -1)] {
            let x = hxx + dx;
            if let Some(y) = (-24..=24).rev().find(|&y| v.has(x, y, (hz * 0.4) as i32)) {
                v.put(x, y + dy - 2, (hz * 0.4) as i32 + 1, B::Vent);
            }
        }
    }
    // The prow: a head at the front, eyes in the swarm's light.
    let px = (-x0) - 3;
    for x in px..px + 8 {
        let uu = (x - px) as f32 / 8.0;
        let hh = 3.5 * (1.0 - uu * uu).max(0.0) + 0.5;
        for y in -3..=4 {
            if (y as f32 - 0.5).abs() > hh {
                continue;
            }
            for z in -3..=3 {
                v.put(x, y, z, B::M(Metal::Armour));
            }
        }
    }
    for &(x, y) in &[(px + 3, 1), (px + 5, 0), (px + 3, -1)] {
        v.put(x, y, 4, B::Eye);
    }
    v.anchor = (0, 0);
    hollow(&mut v);
    v
}

#[allow(dead_code)]
pub fn ship_vox(seed: u64) -> Vox {
    ship_vox_at(seed, 1.0)
}

pub fn ship_model(seed: u64) -> ShipModel {
    let pics = (0..FILL_STATES).map(|i| {
        let v = ship_vox_at(seed, i as f32 / (FILL_STATES - 1) as f32);
        let (cells, socks) = vox_turn(&v, 0, seed);
        Pic { cells: cells.into_iter().map(|c| (c.0, c.1, c.2, c.3, c.4, c.5)).collect(), socks }
    }).collect();
    ShipModel { pics, vox: ship_vox_at(seed, 1.0) }
}

/// The ships' models, by index (made once each).
pub fn ship_for(k: usize) -> std::sync::Arc<ShipModel> {
    static SHIPS: std::sync::LazyLock<std::sync::Mutex<HashMap<usize, std::sync::Arc<ShipModel>>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    SHIPS.lock().unwrap().entry(k).or_insert_with(|| std::sync::Arc::new(ship_model(dft_sim::noise::hash(k as u64, 3, 0, 0xE5E5)))).clone()
}

/// Draw the energy storage ships in the mother swarm: `n` of them, the
/// reserve `reserve` of `ship_e` each, when each was built (game s; those it
/// arrived with have none), at game time `now`. `at(a)` is the swarm's
/// middle radius and half-thickness at angle a, `centre` its middle angle,
/// `alt` its radius.
#[allow(clippy::too_many_arguments)]
pub fn draw_ships(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, at: &dyn Fn(f64) -> (f64, f64), centre: f64, alt: f64, n: usize, built: &[f64], reserve: f64, ship_e: f64, now: f64, real_t: f64, lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    static SHOWN: std::sync::LazyLock<std::sync::Mutex<HashMap<usize, (f32, f64)>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    let mut quads = 0;
    let first = n.saturating_sub(built.len());
    let spacing = 92.0 / alt.max(1.0);
    let mut ends: Vec<((f64, f64), (f64, f64))> = Vec::new();
    for k in 0..n.min(64) {
        let sm = ship_for(k);
        let a = centre + (k as f64 - (n as f64 - 1.0) / 2.0) * spacing;
        let (mid, half) = at(a);
        let rr = mid - half * 0.45 + (real_t * 0.11 + k as f64 * 1.7).sin() * 1.5;
        let c = (a.cos() * rr, a.sin() * rr);
        let ang = (a - std::f64::consts::FRAC_PI_2) as f32;
        // Grown from the keel up, over its first dozen seconds.
        let grown = if k < first { 1.0 } else { ((now - built[k - first]) / 12.0).clamp(0.0, 1.0) as f32 };
        // Its share of the reserve, eased.
        let target = ((reserve - k as f64 * ship_e) / ship_e.max(1.0)).clamp(0.0, 1.0) as f32;
        let fill = {
            let mut m = SHOWN.lock().unwrap();
            let e = m.entry(k).or_insert((target, real_t));
            let dt = (real_t - e.1).clamp(0.0, 1.0) as f32;
            e.0 += (target - e.0) * (dt / 1.5).min(1.0);
            e.1 = real_t;
            e.0
        };
        // (The picture nearest its fill: the plates spread a block a step.)
        let pic = &sm.pics[((fill * (FILL_STATES - 1) as f32).round() as usize).min(FILL_STATES - 1)];
        let (ylo, yhi) = pic.cells.iter().fold((i32::MAX, i32::MIN), |m, c| (m.0.min(c.1), m.1.max(c.1)));
        let span = (yhi - ylo).max(1) as f32;
        let mut ras = Raster::new(scr, to_screen(c.0, c.1), ang);
        let grow_y = ylo as f32 + grown * (span + 2.0);
        for &(x, y, b, _hi, step, g) in &pic.cells {
            if y as f32 > grow_y + 2.0 * unit(x as u64, k as u64) as f32 - 1.0 {
                continue;
            }
            let col3 = match b {
                B::M(mm) => mm.lit(g, step as i32),
                B::Lamp => {
                    // (The stretched membrane between the plates, glowing;
                    // its share of the ship is the charge.)
                    let dith = if unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, k as u64 ^ 0x77) > 0.5 { 0.8 } else { 1.0 };
                    if fill > 0.01 { [lc[0] * lamp * dith, lc[1] * lamp * dith, lc[2] * lamp * dith] } else { [0.06, 0.07, 0.07] }
                }
                B::Eye => if grown >= 1.0 { [lc[0] * lamp, lc[1] * lamp, lc[2] * lamp] } else { [0.06, 0.07, 0.07] },
                B::Vent => if fill > 0.01 { [(lc[0] * 1.5).min(1.0), (lc[1] * 1.3).min(1.0), (lc[2] * 1.5).min(1.0)] } else { [0.06, 0.07, 0.07] },
                _ => [0.06, 0.07, 0.07],
            };
            ras.put(x as f32, y as f32, lin(col3));
        }
        quads += ras.flush(pos, col);
        // Couriers at its growing keel while it is built.
        if grown < 1.0 {
            for i in 0..14 {
                let u = unit(i, k as u64) - 0.5;
                let lx = u * SW as f64 * 0.9;
                let ly = grow_y as f64 - SH as f64 / 2.0 + 2.0 * (now * 2.0 + i as f64).sin();
                let (ca, sa) = ((ang as f64).cos(), (ang as f64).sin());
                let (wx, wy) = (c.0 + lx * ca - ly * sa, c.1 + lx * sa + ly * ca);
                crate::machines::draw_courier(scr, to_screen(wx, wy), (k * 31 + i as usize) as u32, (1.0, 0.0), lc, lamp, pos, col);
            }
        }
        let (ca, sa) = ((ang as f64).cos(), (ang as f64).sin());
        let end = |lx: f64| (c.0 + lx * ca, c.1 + lx * sa);
        ends.push((end(-(SW as f64) / 2.0 + 2.0), end(SW as f64 / 2.0 - 4.0)));
    }
    let _ = &ends;
    quads
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One piece, blocks touching at faces, edges or corners.
    fn whole(v: &Vox) -> bool {
        let Some(&first) = v.cells.keys().next() else { return false };
        let mut seen = std::collections::HashSet::from([first]);
        let mut todo = vec![first];
        while let Some((x, y, z)) = todo.pop() {
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        let c = (x + dx, y + dy, z + dz);
                        if v.cells.contains_key(&c) && seen.insert(c) {
                            todo.push(c);
                        }
                    }
                }
            }
        }
        seen.len() == v.cells.len()
    }

    #[test]
    fn every_accumulator_design_is_whole_with_its_organs_at_every_device() {
        let p = machines::params();
        for k in 0..acc_variants() {
            for tier in 0..5u8 {
                let (v, rv) = acc_vox(acc_design_seed(ACC_SEED, k), tier, &p);
                assert!(whole(&v), "design {k} tier {tier}: chassis in pieces");
                assert!(whole(&rv), "design {k} tier {tier}: reactor in pieces");
                assert!(!v.hold.is_empty(), "design {k}: no receiving bay");
                assert_eq!(v.sockets.len(), 8, "design {k}: four hips, near and far");
                assert!(v.cells.values().filter(|b| **b == B::Eye).count() >= 6, "design {k}: its eyes");
                assert!(v.cells.values().any(|b| *b == B::Lamp), "design {k}: no export cells");
                assert!(v.cells.values().any(|b| *b == B::Vent), "design {k} tier {tier}: no stack mouths");
                assert!(rv.cells.values().any(|b| *b == B::Vent), "design {k} tier {tier}: the reactor's seams");
            }
        }
    }

    #[test]
    fn accumulator_designs_differ_and_repeat_by_seed() {
        let p = machines::params();
        let shape = |k: usize| {
            let (v, _) = acc_vox(acc_design_seed(ACC_SEED, k), 0, &p);
            let mut c: Vec<_> = v.cells.into_iter().collect();
            c.sort_by_key(|e| e.0);
            c
        };
        assert_eq!(shape(0), shape(0));
        let shapes: std::collections::HashSet<_> = (0..acc_variants()).map(|k| format!("{:?}", shape(k))).collect();
        assert_eq!(shapes.len(), acc_variants(), "designs repeat");
    }

    #[test]
    fn the_accumulators_numbers_shape_it() {
        let p = machines::params();
        let dseed = acc_design_seed(ACC_SEED, 0);
        let span = |v: &Vox, f: fn(&(i32, i32, i32)) -> i32| {
            let xs: Vec<i32> = v.cells.keys().map(f).collect();
            xs.iter().max().unwrap() - xs.iter().min().unwrap()
        };
        let (v0, r0) = acc_vox(dseed, 0, &p);
        let (v1, r1) = acc_vox(dseed, 0, &p.with(&[("accumulator.length", 220.0), ("accumulator.heart_r", 22.0)]));
        let grew = span(&v1, |c| c.0) - span(&v0, |c| c.0);
        assert!((grew - 50).abs() <= 3, "length: grew {grew} for 50");
        assert!(span(&r1, |c| c.0) > span(&r0, |c| c.0), "the reactor's size");
        let tall = p.with(&[("accumulator.hull_h_min", 60.0), ("accumulator.hull_h_max", 60.0)]);
        let (v2, _) = acc_vox(dseed, 0, &tall);
        // (The maw sits under the front section's roof.)
        let maw_top = |v: &Vox| v.hold.iter().map(|c| c.1).max().unwrap();
        assert!(maw_top(&v2) >= 55 && maw_top(&v0) <= 48, "the hull's height: maw tops {} and {}", maw_top(&v0), maw_top(&v2));
        assert_eq!(acc_hips(&p.with(&[("accumulator.hip_inset", 30.0)]))[0], 30);
    }
}
