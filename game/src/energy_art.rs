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

pub(crate) fn unit(a: u64, b: u64) -> f64 {
    dft_sim::noise::unit(dft_sim::noise::hash(a, b as i64, 0, 0xEA27))
}

#[allow(dead_code)]
pub(crate) fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

pub(crate) fn smooth(t: f64) -> f64 {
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
    ap(&p, "ride") + ap(&p, "collar_h") + ap(&p, "lobe_h_max") + ap(&p, "cap_steps") * ap(&p, "cap_step") + ap(&p, "mast_max") + 10.0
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
    /// (Read by the machine viewer only.)
    #[allow(dead_code)]
    pub reactor: Vec<Pic>,
    /// Where its parts are (model metres), for the devices' drawing.
    pub geo: AccGeo,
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

/// Where an Accumulator's parts are, in model metres (x along its walk from
/// its middle, +x its front; y up from the collar's underside): what the
/// devices' drawing (acc_devices.rs) works on.
#[derive(Clone, Debug, Default)]
pub struct AccGeo {
    /// The core's half-width, the lobes' foot (the collar's top), the maw's
    /// foot and height, its half-width, the mouth's height.
    pub core_half: i32,
    pub y0: i32,
    pub maw_y: i32,
    pub maw_h: i32,
    pub maw_w: i32,
    pub mouth_h: i32,
    /// The lobes' rows: (y, inner x, outer x), the front lobe's at +x, the
    /// rear's at -x (given as positive).
    pub front: Vec<(i32, i32, i32)>,
    pub rear: Vec<(i32, i32, i32)>,
    /// The plate bands' seams (y; their lit lips a block above).
    pub bands: Vec<i32>,
    /// The stacks' mouths (x, y), the crown's top (x, y), the rear
    /// shoulder's deck (x, y), the pods (x, y).
    pub stacks: Vec<(i32, i32)>,
    pub crown: (i32, i32),
    pub shoulder: (i32, i32),
    pub pods: Vec<(i32, i32)>,
}

/// Build the chassis and reactor of the design with seed `dseed`, for
/// device tier `tier`, from the numbers `p`. (The tests' way in.)
#[cfg(test)]
pub fn acc_vox(dseed: u64, tier: u8, p: &Params) -> (Vox, Vox) {
    let (v, rv, _) = acc_vox_geo(dseed, tier, p);
    (v, rv)
}

fn acc_vox_geo(dseed: u64, tier: u8, p: &Params) -> (Vox, Vox, AccGeo) {
    let mut geo = AccGeo::default();
    let seed = dseed;
    let r = |s: u64| unit(seed, s);
    let ri = |s: u64, lo: i32, hi: i32| if hi <= lo { lo } else { lo + (r(s) * (hi - lo + 1) as f64).floor().min((hi - lo) as f64) as i32 };
    // A design's pick from a _min/_max pair.
    let rng = |s: u64, k: &str| ri(s, api(p, &format!("{k}_min")), api(p, &format!("{k}_max")));
    let a = |m: Metal| B::M(m);
    let mut v = Vox::default();
    // The vertical form (Benjamin, 16 Dec: "a more vertical setup ... bi-lobe
    // look and a cenrtal recessed core ... legs in more of a circular central
    // collar ... reactor hanging below and well off the ground ... taller
    // than it is wide"; the director's Twin Stoves on a Bustle Ring): two
    // lobes either side of a recessed core over a faceted collar; fuel in at
    // the top (a maw in the cleft), fire down the core, the heart below.
    // Model x along its walk from its middle (+x its front), y up from the
    // collar's underside, z its depth (+z toward the camera).
    let collar_h = api(p, "collar_h").max(4);
    let collar_r = api(p, "collar_r").max(12);
    let core_half = (api(p, "core_w").max(4) + 1) / 2;
    let lobe_w = rng(10, "lobe_w").max(10) as f32;
    // (Its shares picked within their ranges by the design (Benjamin, 17 Dec: "more variation
    // between the different models"), keeping the two lobes and the cleft between them.)
    let span = |k: &str, s: u64| -> f64 {
        let (lo, hi) = (ap(p, &format!("{k}_min")), ap(p, &format!("{k}_max")));
        if hi > lo { lo + (hi - lo) * r(s) } else { ap(p, k) }
    };
    let (widest, waist, top_w) = (span("lobe_widest", 61) as f32, ap(p, "lobe_waist") as f32, span("lobe_top", 62) as f32);
    let lobe_depth = ap(p, "lobe_depth") as f32;
    let h_front = rng(11, "lobe_h").max(20);
    let h_rear = (h_front as f64 * span("rear_lobe", 63)).round() as i32;
    let (cleft_from, cleft) = (ap(p, "cleft_from") as f32, api(p, "cleft"));
    let y0 = collar_h; // the lobes stand on the collar
    // The collar: an octagon seen from the side (its top and bottom corners
    // chamfered), round in plan; facet seams, its middle face lit, the side
    // facets in shadow, its ends sinew; a lit slot through its middle.
    let open = api(p, "collar_open").max(1);
    for x in -collar_r..=collar_r {
        let cut = (x.abs() - (collar_r - collar_h / 2)).max(0);
        let zr = (((collar_r * collar_r - x * x).max(0)) as f32).sqrt() as i32;
        for y in cut..=collar_h - cut {
            let face = if x.abs() <= 1 * collar_r * 13 / 32 { Metal::Strut } else if x.abs() <= collar_r * 26 / 32 { Metal::Armour } else { Metal::Sinew };
            let seam = [collar_r * 13 / 32, collar_r * 26 / 32].contains(&x.abs());
            for z in -zr..=zr {
                let b = if x.abs() <= open && z >= zr - 1 && y > 1 && y < collar_h - 1 { B::Vent } else if seam && z >= zr - 1 { a(Metal::Dark) } else { a(face) };
                v.put(x, y, z, b);
            }
        }
    }
    // The hips: faceted cowls at the ring's angle (sin of it times its
    // radius), near and far, over the collar's lower edge.
    let hx = ((ap(p, "hip_ring").to_radians().sin()) * collar_r as f64).round() as i32;
    let zr_h = (((collar_r * collar_r - hx * hx).max(0)) as f32).sqrt() as i32;
    for &x in &[-hx, hx] {
        for near in [true, false] {
            let zc = if near { zr_h } else { -zr_h };
            for dy in -3..=3i32 {
                let w = 5 - dy.abs() / 2;
                for dx in -w..=w {
                    for dz in -2..=2 {
                        v.put(x + dx, 2 + dy, zc + dz, a(if dy.abs() == 3 || dx.abs() == w { Metal::Bone } else { Metal::Armour }));
                    }
                }
            }
        }
    }
    // Sockets: each leg's hip by the sim's order, near legs 0 and 2, far 1
    // and 3 (picked by x among each side's four).
    for &(x, near) in &[(-hx, true), (-hx, false), (hx, true), (hx, false), (-hx, true), (-hx, false), (hx, true), (hx, false)] {
        v.sockets.push((x, 0, if near { zr_h + 2 } else { -zr_h - 2 }, near));
    }
    // A lobe's outer half-width at height t (0 at the collar, 1 at its top):
    // a stepped curve, narrower at the waist, widest at `widest`, `top_w` at
    // its top.
    let width_at = |t: f32| -> f32 {
        let w = if t < widest { waist + (1.0 - waist) * (1.0 - (1.0 - t / widest).powi(2)) } else { 1.0 - (1.0 - top_w) * ((t - widest) / (1.0 - widest)).powf(1.6) };
        lobe_w * w
    };
    let bands: Vec<i32> = {
        let mut b = Vec::new();
        let mut y = rng(12, "band");
        while y < h_front {
            b.push(y);
            // (Fusion's skin slick: bands half as far apart again.)
            let gap = rng(13 + y as u64, "band").max(3);
            y += if tier == 2 { gap * 3 / 2 } else { gap };
        }
        b
    };
    let mut lobe_cells = |v: &mut Vox, front: bool| {
        let h = if front { h_front } else { h_rear };
        let s = if front { 1 } else { -1 };
        for yy in 0..h {
            let t = yy as f32 / h as f32;
            let mut w = width_at(t);
            if !front && t > 0.8 {
                // (The rear lobe's dome over its last fifth.)
                w *= (1.0 - ((t - 0.8) / 0.2).powi(2)).max(0.0).sqrt();
            }
            let tc = (yy as f32 / h_front as f32 - cleft_from).max(0.0) / (1.0 - cleft_from);
            let inner = core_half + (tc * cleft as f32) as i32;
            let outer = core_half + w as i32;
            if outer <= inner {
                continue;
            }
            let cx = (inner + outer) as f32 / 2.0;
            let hw = (outer - inner) as f32 / 2.0;
            let y = y0 + yy;
            if front {
                geo.front.push((y, inner, outer));
            } else {
                geo.rear.push((y, inner, outer));
            }
            let roof = yy >= h - 3;
            let band = bands.iter().find(|&&b| b == yy || b + 1 == yy).copied();
            for xa in inner..=outer {
                let u = (xa as f32 - cx) / hw.max(1.0);
                let zr = (lobe_depth * lobe_w * 0.5 * (1.0 - u * u).max(0.0).sqrt()) as i32;
                let x = s * xa;
                for z in -zr..=zr {
                    let face = z >= zr - 1;
                    let near_core = xa < inner + 3;
                    let m = if roof {
                        Metal::Dark
                    } else if face && !near_core && band == Some(yy) {
                        Metal::Dark
                    } else if face && !near_core && band.is_some_and(|b| b + 1 == yy) {
                        Metal::Light
                    } else if front && xa >= outer - 1 {
                        // (Its outer front edge in shadow.)
                        Metal::Sinew
                    } else if !front && xa >= outer - 1 {
                        // (A light rim on the rear flank.)
                        Metal::Light
                    } else if !front && t > 0.55 {
                        Metal::Strut
                    } else {
                        Metal::Armour
                    };
                    v.put(x, y, z, a(m));
                }
            }
        }
    };
    lobe_cells(&mut v, true);
    lobe_cells(&mut v, false);
    geo.bands = bands.iter().map(|b| y0 + b).collect();
    // The core: recessed between the lobes, dark, crossed by bone vertebrae;
    // its bottom widening into a lit mouth (the device's fire), brightest at
    // its foot. It rises to the maw at the bottom of the cleft.
    let recess = api(p, "core_recess").max(1);
    let zr_core = (lobe_depth * lobe_w * 0.5) as i32 - recess;
    let maw_y = y0 + (cleft_from * h_front as f32) as i32;
    let rib = api(p, "rib_every").max(2);
    let (mouth_h, mouth) = (api(p, "mouth_h").max(2), api(p, "mouth").max(0));
    for y in y0..maw_y {
        let into_mouth = y - y0 < mouth_h;
        let wide = if into_mouth { core_half + mouth * (mouth_h - (y - y0)) / mouth_h } else { core_half };
        for x in -wide..=wide {
            for z in -zr_core..=zr_core {
                let front = z >= zr_core - 1;
                let b = if into_mouth && front {
                    B::Vent
                } else if front && (y - y0) % rib == 0 {
                    a(Metal::Bone)
                } else {
                    a(Metal::Dark)
                };
                // (The mouth is cut back into the lobes' inner feet.)
                if into_mouth && x.abs() > core_half {
                    for zz in zr_core..=zr_core + recess + 4 {
                        v.cells.remove(&(x, y, zz));
                    }
                }
                v.put(x, y, z, b);
            }
        }
    }
    // The maw at the bottom of the cleft: fuel comes in here (the hold),
    // between jaws of bone teeth.
    let mw = (rng(20, "maw_w").max(6) + 1) / 2;
    let mh = rng(22, "maw_h").max(4);
    geo.core_half = core_half;
    geo.y0 = y0;
    geo.maw_y = maw_y;
    geo.maw_h = mh;
    geo.maw_w = mw;
    geo.mouth_h = mouth_h;
    let mut hold = Vec::new();
    for y in maw_y..maw_y + mh {
        for x in -mw..=mw {
            for z in -zr_core..=zr_core {
                v.put(x, y, z, if z == zr_core { B::Hold } else { a(Metal::Dark) });
            }
            hold.push((x, y, zr_core));
        }
    }
    v.hold = hold;
    let teeth = api(p, "teeth").max(2);
    for i in 0..teeth {
        let tx = -mw + i * (2 * mw) / (teeth - 1).max(1);
        for d in 0..2 {
            v.put(tx, maw_y + mh - 1 - d, zr_core + 1, a(Metal::Bone));
            v.put(tx, maw_y + d, zr_core + 1, a(Metal::Bone));
        }
    }
    for x in -mw - 1..=mw + 1 {
        v.put(x, maw_y + mh, zr_core + 1, a(Metal::Bone));
        v.put(x, maw_y - 1, zr_core + 1, a(Metal::Bone));
        for z in -zr_core..=zr_core {
            v.put(x, maw_y - 1, z, a(Metal::Bone));
        }
    }
    for &cx in &[-mw - 1, mw + 1] {
        v.put(cx, maw_y + mh + 1, zr_core + 1, B::Lamp);
    }
    // The front lobe's crown: a stepped cap, each step inset and chamfered,
    // the darkest value, a band of the swarm's lamps on its first step; a
    // mast on it, tipped with a lamp.
    let (steps, step_h, inset) = (api(p, "cap_steps").max(1), api(p, "cap_step").max(2), api(p, "cap_inset").max(1));
    let lamps_every = api(p, "cap_lamps_every").max(2);
    let top_t = 1.0f32;
    let tc = (h_front as f32 / h_front as f32 - cleft_from) / (1.0 - cleft_from);
    let mut inner = core_half + (tc * cleft as f32) as i32;
    let mut outer = core_half + width_at(top_t) as i32;
    let mut y = y0 + h_front;
    for st in 0..steps {
        inner += inset;
        outer -= inset;
        if outer - inner < 3 {
            break;
        }
        let cx = (inner + outer) as f32 / 2.0;
        let hw = (outer - inner) as f32 / 2.0;
        for dy in 0..step_h {
            let ch = (dy - step_h + 2).max(0); // the chamfer at its top
            for xa in inner + ch..=outer - ch {
                let u = (xa as f32 - cx) / hw.max(1.0);
                let zr = (lobe_depth * lobe_w * 0.42 * (1.0 - u * u).max(0.0).sqrt()) as i32 - st * inset;
                for z in -zr.max(1)..=zr.max(1) {
                    let lamp = st == 0 && dy == step_h / 2 && z == zr.max(1) && (xa - inner) % lamps_every == 0;
                    v.put(xa, y + dy, z, if lamp { B::Eye } else { a(Metal::Dark) });
                }
            }
        }
        y += step_h;
    }
    let mx = (inner + outer) / 2;
    // (No mast on antimatter: its horseshoe is the crown, and nothing passes through it (the
    // director, round 2).)
    if tier != 3 {
        let mast = rng(31, "mast");
        for yy in y..y + mast {
            v.put(mx, yy, 0, a(if (yy / 3) % 2 == 0 { Metal::Armour } else { Metal::Dark }));
        }
        v.put(mx, y + mast, 0, B::Eye);
    }
    geo.crown = (mx, y);
    // A cluster of eyes low on the front lobe's outer face, under a bone brow.
    let ex = core_half + (width_at(0.1) * 0.7) as i32;
    let zf = (lobe_depth * lobe_w * 0.5 * 0.7) as i32 + 1;
    for &(dx, dy) in &[(0, 8), (2, 9), (4, 8), (1, 6), (3, 6), (5, 7)] {
        v.put(ex + dx, y0 + dy, zf, B::Eye);
    }
    for dx in -1..=6 {
        v.put(ex + dx, y0 + 11, zf, a(Metal::Bone));
    }
    // The rear lobe's shoulder: the stacks, by the device it runs, each named
    // by its silhouette (tapered sooted chimneys; a waisted cooling tower; a
    // bone ring round a glowing core; paired horns; a dark crown), never in
    // the cleft.
    let deck = y0 + (ap(p, "stack_at") as f32 * h_rear as f32) as i32;
    let sx = -(core_half + (width_at(ap(p, "stack_at") as f32) * 0.62) as i32);
    let base_h = api(p, "stack_base_h").max(2);
    let pad = api(p, "stack_base_pad").max(1);
    let base = |v: &mut Vox, cx: i32, hw: i32| {
        for y in deck - 4..deck + base_h {
            let w = hw + pad + if y < deck { 1 } else { 0 };
            v.fill(cx - w, cx + w, y, y, -w, w, a(if y == deck + base_h - 1 { Metal::Bone } else { Metal::Armour }));
        }
    };
    let top0 = deck + base_h;
    geo.shoulder = (sx, deck);
    match tier {
        0 => {
            // (The art director, 17 Dec: unequal chimneys, each leaning a
            // block aside every 6-9 m, each its own way, a lit ring of fire
            // 3 m under its mouth.)
            let n = rng(40, "chimneys").max(1);
            let mut cx = sx + 6;
            for i in 0..n {
                let w = rng(45 + i as u64, "chimney_w").max(2);
                cx -= w + pad + 1;
                base(&mut v, cx, w);
                let tall = rng(41 + i as u64, "chimney_h").max(6) + (i as i32 * 7) % 11;
                let lean = if r(47 + i as u64) < 0.5 { -1 } else { 1 };
                let every = ri(48 + i as u64, 6, 9);
                let mut ox = 0;
                for y in 0..tall {
                    if y > 0 && y % every == 0 {
                        ox += lean;
                    }
                    let ww = (w - (2 * y / tall)).max(2);
                    let soot = y > tall - 6 || y % 9 == 8;
                    let ring = y == tall - 3 || y == tall - 4;
                    v.fill(cx + ox - ww, cx + ox + ww, top0 + y, top0 + y, -ww, ww, if ring { B::Vent } else { a(if soot { Metal::Dark } else { Metal::Armour }) });
                }
                let ww = (w - 1).max(2);
                v.fill(cx + ox - ww + 1, cx + ox + ww - 1, top0 + tall, top0 + tall, -ww + 1, ww - 1, B::Vent);
                geo.stacks.push((cx + ox, top0 + tall));
                cx -= w + pad + 1;
            }
        }
        1 => {
            let tall = api(p, "tower_h").max(6);
            let r0 = ap(p, "tower_r").max(3.0) as f32;
            let waist = ap(p, "tower_waist") as f32;
            let cx = sx;
            for y in -6..tall {
                let t = (y.max(0)) as f32 / tall as f32;
                let rr = (r0 * (1.0 - waist * (std::f32::consts::PI * t.powf(0.8)).sin())) as i32 + if y < 0 { 2 } else { 0 };
                // (A shell a block thick: every block between its outer and
                // inner circles, so it holds together.)
                for dx in -rr..=rr {
                    let dz = ((rr * rr - dx * dx) as f32).sqrt() as i32;
                    let di = ((((rr - 1) * (rr - 1) - dx * dx).max(0)) as f32).sqrt() as i32;
                    for z in di..=dz {
                        v.put(cx + dx, top0 + y, z, a(if y % 7 == 6 { Metal::Dark } else { Metal::Armour }));
                        v.put(cx + dx, top0 + y, -z, a(Metal::Armour));
                    }
                }
            }
            let rr = (r0 * (1.0 - waist * (std::f32::consts::PI * 1.0f32).sin())) as i32;
            geo.stacks.push((cx, top0 + tall));
            for dx in -rr..=rr {
                let dz = ((rr * rr - dx * dx) as f32).sqrt() as i32;
                v.put(cx + dx, top0 + tall, dz, B::Vent);
                v.put(cx + dx, top0 + tall, -dz, B::Vent);
            }
        }
        2 => {
            // (No stack: a plasma arch spans the V of sky instead, drawn live
            // by acc_devices.rs; a low bone saddle on the shoulder it springs
            // from.)
            base(&mut v, sx, 4);
            geo.stacks.push((sx, top0));
        }
        99 => {
            let rr = api(p, "ring_r").max(4);
            let rh = api(p, "ring_h").max(3);
            let th = api(p, "ring_thick").max(1);
            let cx = sx;
            base(&mut v, cx, rr - 1);
            for y in 0..rh {
                for dx in -rr..=rr {
                    for dz in -rr..=rr {
                        let d = ((dx * dx + dz * dz) as f32).sqrt();
                        if d <= rr as f32 && d > (rr - th) as f32 {
                            v.put(cx + dx, top0 + y, dz, a(if y % 4 == 3 { Metal::Armour } else { Metal::Bone }));
                        }
                    }
                }
            }
            for y in 0..rh + 3 {
                for dx in -3i32..=3 {
                    for dz in -3i32..=3 {
                        if dx * dx + dz * dz <= 9 {
                            v.put(cx + dx, top0 + y, dz, if y >= rh - 2 || dz == 3 { B::Vent } else { a(Metal::Dark) });
                        }
                    }
                }
            }
        }
        3 => {
            let hh = api(p, "horn_h").max(8);
            let hw = api(p, "horn_w").max(2);
            let curve = ap(p, "horn_curve") as f32;
            let cx = sx;
            base(&mut v, cx, hw + 5);
            for side in [-1i32, 1] {
                for y in 0..hh {
                    let t = y as f32 / hh as f32;
                    let off = side as f32 * (5.0 + curve * t * t);
                    let w = ((hw as f32) * (1.0 - 0.8 * t)).max(1.0) as i32;
                    let x = cx + off as i32;
                    v.fill(x - w, x + w, top0 + y, top0 + y, -w, w, a(if y % 8 == 7 { Metal::Bone } else { Metal::Dark }));
                }
                let x = cx + (side as f32 * (5.0 + curve)) as i32;
                v.put(x, top0 + hh, 0, B::Vent);
                geo.stacks.push((x, top0 + hh));
            }
            v.fill(cx - 2, cx + 2, top0, top0, -2, 2, B::Vent);
        }
        _ => {
            let cr = api(p, "crown_r").max(4);
            let ch = api(p, "crown_h").max(3);
            let spikes = api(p, "crown_spikes").max(3);
            let cx = sx;
            for y in deck - 2..deck + ch {
                v.fill(cx - cr, cx + cr, y, y, -cr, cr, a(Metal::Dark));
            }
            for i in 0..spikes {
                let ang = std::f32::consts::TAU * i as f32 / spikes as f32;
                let (px, pz) = (cx + (ang.cos() * (cr - 1) as f32) as i32, (ang.sin() * (cr - 1) as f32) as i32);
                for y in 0..ch / 2 + 3 {
                    v.put(px, deck + ch + y, pz, a(if y % 3 == 2 { Metal::Bone } else { Metal::Dark }));
                }
            }
            v.fill(cx - 2, cx + 2, deck + ch, deck + ch, -2, 2, B::Vent);
            geo.stacks.push((cx, deck + ch + ch / 2 + 3));
        }
    }
    // The export pods: charge leaves in pods on bone stalks down the rear
    // lobe's outer flank, glowing (lamps, lit with its charge from the
    // bottom up).
    let pods = rng(23, "export_pods").max(1);
    let pr = api(p, "pod_r").max(2);
    let (pf, pt) = (ap(p, "pods_from") as f32, ap(p, "pods_to") as f32);
    for i in 0..pods {
        let t = pf + (pt - pf) * i as f32 / (pods - 1).max(1) as f32;
        let yy = y0 + (t * h_rear as f32) as i32;
        let edge = core_half + width_at(t) as i32;
        let px = -(edge + pr + 1);
        geo.pods.push((px - pr, yy));
        let pz = if i % 2 == 0 { (lobe_depth * lobe_w * 0.2) as i32 } else { -(lobe_depth * lobe_w * 0.2) as i32 };
        for x in px..=-edge {
            v.put(x, yy, pz, a(Metal::Bone));
        }
        for dx in -pr..=pr {
            for dy in -pr..=pr {
                for dz in -pr..=pr {
                    if dx * dx + dy * dy + dz * dz <= pr * pr {
                        v.put(px - pr + dx, yy + dy, pz + dz, B::Lamp);
                    }
                }
            }
        }
    }
    v.anchor = (0, 0);
    hollow(&mut v);
    (v, heart_vox(tier, p), geo)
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

/// The hips along its walk (model x), rear to front: on the collar's ring
/// at its angle, outer and inner legs sharing a side.
#[allow(dead_code)]
pub fn acc_hips(p: &Params) -> [i32; 4] {
    let hx = ((ap(p, "hip_ring").to_radians().sin()) * api(p, "collar_r").max(12) as f64).round() as i32;
    [-hx, -hx, hx, hx]
}

/// Bake both models at the seven turns (`all`), or only at the game's own
/// turn (`yaw`; the others left empty): the game draws one, and baking all
/// seven stalled the frame some 50 ms when one first came into view or
/// changed device (the performance critic, 17 Dec).
pub fn acc_model(dseed: u64, tier: u8, p: &Params, all: bool) -> AccModel {
    let (v, rv, geo) = acc_vox_geo(dseed, tier, p);
    let only = api(p, "yaw").clamp(-3, 3);
    let bake = |m: &Vox| -> Vec<Pic> {
        (-3..=3).map(|k| {
            if !all && k != only {
                return Pic { cells: Vec::new(), socks: Vec::new() };
            }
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
    AccModel { chassis: bake(&v), reactor, geo, vox: v, rvox: rv }
}

/// The baked models, by (body seed, design, tier) and the numbers'
/// generation (made once each; a change of numbers makes them afresh, as the
/// haulers' are).
#[allow(clippy::type_complexity)]
static MODELS: std::sync::LazyLock<std::sync::Mutex<HashMap<(u64, usize, u8, u64, bool), std::sync::Arc<AccModel>>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

/// Design `k` (taken among the variants) of body seed `seed` at tier `tier`.
pub fn model_for(seed: u64, k: usize, tier: u8) -> std::sync::Arc<AccModel> {
    model_with(seed, k, tier, false)
}

/// As `model_for`, every turn baked (the machine viewer turns it).
#[allow(dead_code)]
pub fn model_for_turns(seed: u64, k: usize, tier: u8) -> std::sync::Arc<AccModel> {
    model_with(seed, k, tier, true)
}

fn model_with(seed: u64, k: usize, tier: u8, all: bool) -> std::sync::Arc<AccModel> {
    let p = machines::params();
    let k = k % api(&p, "variants").max(1) as usize;
    let key = (seed, k, tier, p.generation, all);
    let mut m = MODELS.lock().unwrap();
    if let Some(x) = m.get(&key) {
        return x.clone();
    }
    m.retain(|kk, _| kk.3 == p.generation);
    let x = std::sync::Arc::new(acc_model(acc_design_seed(seed, k), tier, &p, all));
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
    /// Its delivery and waking.
    pub boot: Boot,
}

/// Its delivery and waking (Benjamin, 17 Dec: "delivered from beyond orbit
/// in a package, encasing the entire lower section and folded legs in a heat
/// shield ... hit the ground ... disintegrating the heat plate enclosure.
/// then, the accumulator unfurls its legs ... segment by segment upwards.
/// Then they crash down and lift the bot up. The bot is unlit at this point.
/// It's internal circuitry begins to light up, churn as it rises into the
/// air, then the reactor drops into view and all the mechnisms groan to
/// life"). `t`: seconds since its package hit (less than 0 falling, `fall`
/// 0 to 1 how far); the legs' stage; how lit (0 to 1), how far its heart
/// has dropped into view (0 to 1, overshooting a little), how far its
/// mechanisms have woken (0 to 1).
#[derive(Clone, Copy, Debug)]
pub struct Boot {
    pub t: f64,
    pub fall: f32,
    pub legs: LegBoot,
    pub lit: f32,
    pub heart: f32,
    pub mech: f32,
}

impl Boot {
    pub const AWAKE: Boot = Boot { t: 1e9, fall: 1.0, legs: LegBoot::Stand, lit: 1.0, heart: 1.0, mech: 1.0 };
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
        let span = (t1 - t0).max(1e-3);
        let p = ((now - t0) / span).clamp(0.0, 1.0);
        // (The art director's stride, 17 Dec, as shares of its time: a weight
        // shift to `hold`, the heel off to 0.3, the swing (highest, `lift`, at
        // half way), over its spot by 0.75 and hanging `hover` m over it, then
        // the stamp in the last `settle_s` s; the hull drops as it lands.)
        // (Benjamin, 17 Dec: the phases' joins moved in "fits and jerks".
        // One smooth arc now: along it by smootherstep, up it by a sine
        // leaning late, so the foot rises gently, swings and comes down
        // with speed: no pause, no snap.)
        let heel = hold;
        let u = ((p - hold) / (1.0 - hold)).clamp(0.0, 1.0);
        // (Up first, then over, then down: the foot leaves the ground
        // before it moves along it, and is set down from above, never
        // dragged (Benjamin, 17 Dec: "gingerly sliding it's foot as it
        // scrapes across the ground"). Along it in the middle three
        // quarters of the swing; up by a sine.)
        // (Benjamin, 18 Dec: "I'd prefer the legs rise higher, seek their foothold, and stomp down
        // onto the ground, blasting material away and showing the weight of the bot": straight up
        // to full height over the first 30% of the swing; across at that height to 70%; then
        // hanging over its spot, lowering to `hover` and feeling for its footing (a small search
        // to and fro, settling); then the stamp, falling hard and faster all the way down in the
        // last 12%.)
        let hover_m = ap(&pp, "hover");
        let ua = ((u - 0.25) / 0.45).clamp(0.0, 1.0);
        let mut along = ua * ua * ua * (ua * (ua * 6.0 - 15.0) + 10.0);
        let up_m = if u < 0.3 {
            lift_m * (std::f64::consts::FRAC_PI_2 * u / 0.3).sin()
        } else if u < 0.7 {
            lift_m * (1.0 - 0.04 * ((u - 0.3) / 0.4 * std::f64::consts::PI).sin())
        } else if u < 0.88 {
            let q = smooth((u - 0.7) / 0.18);
            lift_m + (hover_m - lift_m) * q
        } else {
            let q = (u - 0.88) / 0.12;
            hover_m * (1.0 - q * q)
        };
        if (0.7..0.88).contains(&u) {
            // (Feeling for its footing: a step's width to and fro, dying away.)
            let q = (u - 0.7) / 0.18;
            let fr_l = a.foot_r[leg as usize].max(1.0);
            along += (1.5 / fr_l) / (to - from).abs().max(1e-6) * (q * std::f64::consts::TAU * 2.0).sin() * (1.0 - q);
        }
        let l = leg as usize;
        fa[l] = from + (to - from) * along;
        fr[l] = a.foot_r[l] + (to_r - a.foot_r[l]) * along;
        lift[l] = up_m;
        // (The body: a shift away from the lifting foot first, then on its
        // quarter stride through the swing.)
        let shift = ap(&pp, "shift_m") / a.foot_r.iter().sum::<f64>().max(1.0) * 4.0;
        let lean = if p < heel { smooth(p / heel) } else { 1.0 - smooth(((p - heel) / (0.75 - heel)).min(1.0)) };
        let away = -(from - b0).signum() * shift * lean;
        let pm = ((p - hold) / (1.0 - hold)).clamp(0.0, 1.0);
        body_a = b0 + (b1 - b0) * smooth(pm) + away;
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
    let folded = 0.0f32;
    // Its delivery and waking.
    let t = now - a.landed;
    let mut boot = Boot::AWAKE;
    let mut swing = heart + idle * (now * 0.6 + a.id as f64).sin();
    if t < a.wake_s.max(1.0) {
        let g = |k: &str| ap(&pp, k);
        let (alt, under, crouch) = (g("fall_alt"), g("shield_bottom"), g("crouch"));
        let (unf0, unf1, crash1, rise1, light1, heart1, wake1) = (g("unfurl_from"), g("unfurl_to"), g("crash_to"), g("rise_to"), g("light_to"), g("heart_to"), g("wake_to"));
        let pit = if a.pit_r > 0.0 { a.pit_r } else { ground - 4.0 };
        // (The crater's floor is found 2 s after the hit (the simulation looks then); till then it
        // rests where its shield struck. It drops onto the floor from there as a weight falls,
        // over 0.6 s, and settles with a small bounce, instead of in one frame (Benjamin, 18 Dec:
        // "on deployment the accumulator seems to teleport down a bit into it's deplyment
        // position").)
        let pit = if a.pit_r > 0.0 && t >= 0.0 {
            let before = ground - 4.0;
            let q = ((t - 2.0) / 0.6).clamp(0.0, 1.0);
            let fall = q * q;
            let k = (t - 2.6).max(0.0);
            let settle = if q >= 1.0 { 0.06 * (a.pit_r - before).abs().min(30.0) * (-k / 0.25).exp() * (k * 12.0).sin() } else { 0.0 };
            before + (a.pit_r - before) * fall + settle
        } else {
            pit
        };
        let low = pit + crouch;
        if t < 0.0 {
            // Falling from beyond orbit, faster and faster to the very end
            // (fastest as it hits: Benjamin, 17 Dec, it had slowed before the
            // impact, "making the impact look flacid"), its shield's foot
            // reaching the ground as it hits.
            let s = ((now - a.dropped) / (a.landed - a.dropped).max(1e-3)).clamp(0.0, 1.0);
            // (At its own speed the whole way, the speed it hits at: the
            // accuracy critic, 17 Dec.)
            let _ = alt;
            r = ground + under + a.impact_mps.max(1.0) * (a.landed - now).max(0.0);
            // (Let go from beyond anything the view can show, however big the body (Benjamin, 21
            // Dec: "ensure that all orbital entities spawn offscreen and enter view"): the extra
            // height falls away as the cube of the time left, so it still hits at its own speed.)
            if let Some(far) = *SPAWN_R.lock().unwrap() {
                let total = (a.landed - a.dropped).max(1e-3);
                let start = ground + under + a.impact_mps.max(1.0) * total;
                if far > start {
                    r += (far - start) * ((a.landed - now).max(0.0) / total).powi(3);
                }
            }
            boot.fall = s as f32;
            // (Not running while it falls: its stacks vented steam from 28 km
            // up at 2 km/s, each puff asking for fine room at a new place every
            // frame, and the graphics card was lost in seconds (fission and
            // antimatter, 17 Dec).)
            boot.mech = 0.0;
        } else {
            let rise = smooth((t - crash1) / (rise1 - crash1));
            // (Rising in heaves, a groan in each.)
            // (Sizes the cinematic critic asked, 17 Dec, on the lever: they
            // were under a pixel.)
            let big = crate::acc_devices::entry_lever()[1];
            let heave = if (crash1..rise1).contains(&t) { 4.0 * big * ((t - crash1) * 3.0).sin().abs() * (1.0 - rise) } else { 0.0 };
            // (The legs slamming down: the body knocked down and bouncing.)
            let slam = if (crash1..crash1 + 0.8).contains(&t) { let k = t - crash1; 4.0 * big * (-k / 0.25).exp() * (k * 9.0).cos().max(-0.3) } else { 0.0 };
            r = low + (r - low) * rise - heave - slam;
            let mech = smooth((t - heart1) / (wake1 - heart1));
            // (Its mechanisms grinding into motion: a shudder.)
            if (heart1..wake1).contains(&t) {
                r += 2.5 * big * (t * 11.0).sin() * (1.0 - mech) * smooth((t - heart1) / 0.4);
            }
            boot.mech = mech as f32;
        }
        boot.t = t;
        boot.legs = if t < unf0 {
            LegBoot::Folded
        } else if t < unf1 {
            LegBoot::Unfurl(((t - unf0) / (unf1 - unf0)) as f32)
        } else if t < crash1 {
            LegBoot::Crash(((t - unf1) / (crash1 - unf1)) as f32)
        } else {
            LegBoot::Stand
        };
        boot.lit = smooth((t - rise1 + 1.0) / (light1 - rise1 + 1.0)) as f32;
        // (The heart drops into view and bounces once on its stalk.)
        let hk = ((t - light1) / (heart1 - light1)).max(0.0);
        boot.heart = if hk <= 0.0 { 0.0 } else if hk < 1.0 { smooth(hk) as f32 } else { (1.0 + 0.08 * (-(hk - 1.0) * 3.0).exp() * ((hk - 1.0) * 9.0).sin()) as f32 };
        if t < light1 {
            swing = 0.0;
        }
    }
    // (From its hit until a few seconds after it wakes, its height eased toward where it should be
    // over about 0.8 s: the crater's floor is known only 2 s after the hit and its feet are set on
    // it then, and it dropped there in one frame (Benjamin, 18 Dec: "on deployment the
    // accumulator seems to teleport down a bit into it's deplyment position").)
    // (Never mirrored, whichever way it walks: Benjamin, 17 Dec, "the chassis
    // graphics mirror in one frame just after deployment of the reactor.
    // let's hardcode the bot to never flip it's sprite".)
    Pose { mid: at(body_a, r), angle, facing: 1.0, feet, folded, planted, swing, flare, boot }
}

/// Draw it: far legs, the reactor slung under it, the chassis, near legs,
/// its couriers. Lights into `lights` (world x, y, reach, colour 0-255,
/// intensity); what to pour into `puffs`. Returns the blocks drawn.
#[allow(clippy::too_many_arguments)]
pub fn draw(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, a: &dft_sim::swarm::AccView, seed: u64, yaw: Option<i32>, now: f64, real_t: f64, lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, lights: &mut Vec<(f64, f64, f64, [f32; 3], f32)>, puffs: &mut Puffs, ground: Option<&dyn Fn((f64, f64)) -> (f64, f64)>) -> usize {
    let col_start = col.len();
    let p = pose(a, now);
    let pp = machines::params();
    let m = if yaw.is_some() { model_for_turns(seed, a.id as usize, a.tier) } else { model_for(seed, a.id as usize, a.tier) };
    let yi = (yaw.unwrap_or_else(|| api(&pp, "yaw")).clamp(-3, 3) + 3) as usize;
    let leg_n = LegNumbers::read(&pp);
    let p_prev = pose(a, now - 0.25);
    let pic = &m.chassis[yi];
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
    // Its legs (the art director's buttress and column, 17 Dec): hips on
    // the collar's ring, each leg on the side of its foot; the outer legs'
    // thighs rising to a high knee, their shins near-vertical columns; the
    // inner legs bracketing the heart; every knee bent outward, never
    // straight.
    let draw_leg = |ras: &mut Raster, leg: usize| {
        let foot = if p.folded > 0.0 {
            let tucked = (p.mid.0 - up.0 * 14.0, p.mid.1 - up.1 * 14.0);
            let wgt = p.folded as f64;
            (p.feet[leg].0 * (1.0 - wgt) + tucked.0 * wgt, p.feet[leg].1 * (1.0 - wgt) + tucked.1 * wgt)
        } else {
            p.feet[leg]
        };
        let rel = |q: (f64, f64)| ((q.0 - p.mid.0) as f32, (q.1 - p.mid.1) as f32);
        // (Its side: along the length, toward its foot.)
        let (fx, fy) = rel(foot);
        let along = (ca as f32, sa as f32);
        let upv = (-sa as f32, ca as f32);
        let side = if fx * along.0 + fy * along.1 >= 0.0 { 1.0f32 } else { -1.0 };
        let outer = leg == 0 || leg == 3;
        let hip_rel = if outer { (leg_n.hip_out_x * side, leg_n.hip_out_y) } else { (leg_n.hip_in_x * side, leg_n.hip_in_y) };
        let hip = (along.0 * hip_rel.0 + upv.0 * hip_rel.1, along.1 * hip_rel.0 + upv.1 * hip_rel.1);
        let out = (along.0 * side, along.1 * side);
        // (Its foot's velocity over the last quarter second, in the
        // chassis's frame; how high it is; the last footfall.)
        let pf = p_prev.feet[leg];
        let vel = (((foot.0 - pf.0) / 0.25) as f32, ((foot.1 - pf.1) / 0.25) as f32);
        let ground_r = a.foot_r[leg];
        let lifted = ((foot.0.hypot(foot.1) - ground_r) / ap(&pp, "lift").max(1.0)).clamp(0.0, 1.0) as f32;
        let (since_fall, this_fell) = match a.stride {
            Some((l, from, to, _, _, _, t0, _)) => ((now - t0) as f32, {
                // (The foot that came down at t0: the one stepped before
                // this stride's.)
                let order = dft_sim::swarm::stride_order(to - from);
                let i = order.iter().position(|&o| o == l).unwrap_or(0);
                order[(i + 3) % 4] as usize == leg
            }),
            None => (99.0, false),
        };
        let mo = LegMotion { vel, lifted, since_fall, this_fell, t: now as f32 };
        // (Falling, its legs are inside its package.)
        if p.boot.t < 0.0 {
            return;
        }
        // (The ground under a point, in the same metres from its middle: for the toes.)
        let gl = |q: (f32, f32)| -> (f32, f32) {
            match ground {
                Some(g) => {
                    let w = g((p.mid.0 + q.0 as f64, p.mid.1 + q.1 as f64));
                    ((w.0 - p.mid.0) as f32, (w.1 - p.mid.1) as f32)
                }
                // (No ground given (the viewer): level with the foot.)
                None => {
                    let d = (q.0 - fx) * up.0 as f32 + (q.1 - fy) * up.1 as f32;
                    (q.0 - up.0 as f32 * d, q.1 - up.1 as f32 * d)
                }
            }
        };
        draw_one_leg(ras, &leg_n, leg, outer, leg % 2 == 1, hip, (fx, fy), (up.0 as f32, up.1 as f32), out, p.folded, &mo, &p.boot.legs, Some(&gl));
    };
    // (All four behind the hull, the far pair first: the legs rise over the
    // roof and stand clear below the belly, never across its face.)
    let prof_t0 = std::time::Instant::now();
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
    let prof_legs = prof_t0.elapsed().as_secs_f64() * 1000.0;
    // The reactor, slung under the chassis on tendons, swinging; its seams
    // glowing with the device (the heart).
    let hang = ap(&pp, "heart_hang");
    // (Waking, the heart is let down from its holding cell in the belly on
    // its stalk: the cradle lowered with it, from the collar's underside.
    // Benjamin, 17 Dec: "the belly reactor piece seems to spawn from
    // nowhere. maybe create a holding cell in the chassis that deploys
    // it".)
    let deploy = (p.boot.heart as f64).clamp(0.0, 1.0);
    let rtop = (p.mid.0 - up.0 * hang * deploy, p.mid.1 - up.1 * hang * deploy);
    // (Hanging plumb, straight down toward the body's middle whatever the chassis's tilt, with only
    // its pendulum's swing (Benjamin, 18 Dec: "I'd like the reactors to dangle like a plumb
    // line"); its jets and everything round it follow.)
    let ra = up.1.atan2(up.0) - std::f64::consts::FRAC_PI_2 + p.swing;
    // (The heart itself is the device's: acc_devices.rs draws it after the
    // chassis, with the core's contents and the crown.)
    let hr = ap(&pp, "heart_r");
    // (The furnace, fission and fusion drawn at their real burn, eased (the accuracy critic, 18
    // Dec: fusion blazed while it burned 1% of the time); antimatter and the black hole hold
    // what they hold.)
    let (heat, since_out, since_on) = if a.tier > 2 { (1.0, -1.0, -1.0) } else { eased_heat(a.id, a.burning, real_t) };
    // (The furnace ignites as it wakes (Benjamin, 18 Dec: "The furnace is easy and just ignites
    // and begins working"): its fire comes up with the machine.)
    let heat = if a.tier == 0 { heat * smooth(p.boot.mech.clamp(0.0, 1.0) as f64) } else { heat };
    let dev = crate::acc_devices::Dev {
        heat,
        since_out,
        scr,
        to_screen,
        a,
        p: &p,
        geo: &m.geo,
        now,
        real_t,
        lc,
        lamp,
        fill,
        beat: beat_v,
        up,
        cradle: rtop,
        heart_ang: ra,
        heart_r: hr,
        // (Waking, the heart drops into view from under the collar.)
        // (From inside its cell, its middle a little over the collar's
        // underside, to hanging under the cradle; bouncing once on its
        // stalk as the boot's heart overshoots.)
        heart_drop: -(hr + 2.0) + (2.0 * hr + 6.0) * p.boot.heart as f64,
        ground_r: a.foot_r.iter().sum::<f64>() / 4.0,
        ground,
    };
    // Its exhaust's way (Benjamin, 17 Dec: "think logically about the piping
    // and wiring and mechanisms to route exhaust into it's smokestacks"):
    // from the reactor's hood up a duct beside its stalk into its holding
    // cell, up a riser on the core's rear edge to the rear shoulder's deck,
    // and along a manifold under the deck into each stack's foot. The gas in
    // it shown as pulses of the device's glow running up it with the beat;
    // dark while it is cold. (Only for the devices with stacks to feed.)
    let exhausts = a.tier <= 1;
    let running = heat > 0.02 && p.boot.mech > 0.5;
    let pulse = |s: f64| -> [f32; 3] {
        if !running {
            return Metal::Dark.rgb(0.22);
        }
        let q = ((s - now * 9.0) / 16.0).rem_euclid(1.0);
        if q < 0.35 {
            crate::acc_devices::vent_colour(&dev, 0.15 + q * 0.9 + 0.2 * (1.0 - beat_v as f64), false)
        } else {
            Metal::Dark.rgb(0.3)
        }
    };
    // Its tendons, chassis to reactor.
    let mut ras = Raster::new(scr, mid_s, 0.0);
    let nt = api(&pp, "tendons").max(1);
    let half = (ap(&pp, "heart_r") as f32 * 0.9).max(2.0);
    // The stalk: vertebrae from the collar's underside to the cradle.
    {
        let sw = ap(&pp, "stalk_w").max(1.0);
        let n = (hang.max(1.0)).ceil() as i32;
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let (x, y) = (p.mid.0 + (rtop.0 - p.mid.0) * t, p.mid.1 + (rtop.1 - p.mid.1) * t);
            let k = (sw / 2.0).ceil() as i32;
            for j in -k..=k {
                let (wx, wy) = (x + ca * j as f64, y + sa * j as f64);
                let c = if i % 3 == 0 { Metal::Bone.lit(0.5, 0) } else if j.abs() == k { Metal::Dark.rgb(0.2) } else { Metal::Sinew.lit(0.5, 0) };
                ras.put(((wx - p.mid.0) as f32).floor(), ((wy - p.mid.1) as f32).floor(), lin(c));
            }
            // (The exhaust duct beside it, on its rear side: a banded pipe,
            // its gas glowing through a slot down its middle.)
            if exhausts && deploy > 0.0 {
                for j in -(k + 5)..=-(k + 2) {
                    let (wx, wy) = (x + ca * j as f64, y + sa * j as f64);
                    let s = (1.0 - t) * hang * deploy;
                    let c = if i % 4 == 0 { Metal::Dark.lit(0.4, 0) } else if j == -(k + 3) || j == -(k + 4) { pulse(s) } else { Metal::Armour.lit(0.4, -1) };
                    ras.put(((wx - p.mid.0) as f32).floor(), ((wy - p.mid.1) as f32).floor(), lin(c));
                }
            }
        }
    }
    let (rca, rsa) = (ra.cos(), ra.sin());
    for k in (0..nt).map(|i| if nt == 1 { 0.0 } else { -half + 2.0 * half * i as f32 / (nt - 1) as f32 }) {
        let top = to_world(k, 0.0);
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
    // (Its hull's finish, by its design: clean gunmetal, rust-warm, cold steel, bone, or soot;
    // a small shift, never a colour (the director's choice 7: no plate lit; the planet will weigh
    // it as wear).)
    let finish: [f32; 3] = match (unit(seed ^ (a.id as u64).wrapping_mul(0x9E37_79B9), 0xF1A) * 5.0) as u32 {
        0 => [1.0, 1.0, 1.0],
        1 => [1.07, 0.97, 0.88],
        2 => [0.92, 0.98, 1.07],
        3 => [1.06, 1.04, 0.96],
        _ => [0.86, 0.85, 0.84],
    };
    // (The hull's still blocks baked once a design: their skin, finish and linear colour; each
    // frame only the live ones are worked out (the performance pass, 18 Dec: many Accumulators
    // as scenery). A block is still if its skin is the same at four moments: the skin reads only
    // the design, the device and the clock.)
    let baked = baked_hull((pic.cells.as_ptr() as usize, pic.cells.len(), pp.generation), a.tier, finish, || {
        let at = |dt: f64| crate::acc_devices::Dev { real_t: dev.real_t + dt, ..dev };
        let ds = [at(0.0), at(1.37), at(5.91), at(13.3)];
        pic.cells
            .iter()
            .map(|&(x, y, b, _, step, g)| match b {
                B::M(mm) => {
                    let cs: Vec<[f32; 3]> = ds.iter().map(|d| crate::acc_devices::skin(d, x, y, mm, g, step).unwrap_or_else(|| mm.lit(g, step as i32))).collect();
                    if cs.iter().all(|c| *c == cs[0]) {
                        let c = cs[0];
                        Some(lin([c[0] * finish[0], c[1] * finish[1], c[2] * finish[2]]))
                    } else {
                        None
                    }
                }
                _ => None,
            })
            .collect()
    });
    // (Zoomed out, where a drawn cell is g metres, one cell of each g x g in the model (the last
    // laid there, as the drawing would keep): 1/g^2 of the work (the performance pass, 18 Dec).)
    let gm = grid_cells_m(scr.mpp);
    let picks = thinned(pic, (pic.cells.as_ptr() as usize, pic.cells.len(), pp.generation), gm);
    for &ci in picks.iter() {
        let (x, y, b, hi, step, g) = pic.cells[ci];
        if let Some(c) = baked.get(ci).copied().flatten() {
            ras.put(lx(x as f32), y as f32, c);
            continue;
        }
        let c = match b {
            B::M(mm) => crate::acc_devices::skin(&dev, x, y, mm, g, step).unwrap_or_else(|| mm.lit(g, step as i32)),
            B::Hold => {
                if hi >= 0 && (hi as f32) < a.hopper * n_hold as f32 {
                    let gg = unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, 0x0E) as f32;
                    ground_c(a, 0.8 + 0.25 * gg)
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
                // (The core's mouth, low on the body: brightest at its foot,
                // dithered dimmer up it.)
                let low = (y as f64 / 40.0) < 1.0;
                let up_q = if low { ((y as f64 - 12.0) / 20.0).clamp(0.0, 1.0) * 0.3 } else { 0.0 };
                let dq = (unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, 0x40C) - 0.5) * 0.15;
                let up_q = up_q + if low { dq } else { 0.0 };
                // (Each device its own palette: the art director's choice 2.)
                if a.tier == 0 && !a.burning {
                    Metal::Dark.rgb(0.05)
                } else {
                    crate::acc_devices::vent_colour(&dev, 0.2 + up_q + 0.25 * (1.0 - beat_v as f64), low)
                }
            }
            _ => Metal::Dark.rgb(0.2),
        };
        // (Waking, it lights up block by block: unlit, every lamp, eye and
        // glow dark until its turn.)
        let c = if p.boot.lit < 1.0 && matches!(b, B::Lamp | B::Eye | B::Vent) && unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, 0xB007) as f32 >= p.boot.lit { Metal::Dark.rgb(0.15) } else { c };
        let c = if matches!(b, B::M(_)) { [c[0] * finish[0], c[1] * finish[1], c[2] * finish[2]] } else { c };
        ras.put(lx(x as f32), y as f32, lin(c));
    }
    quads += ras.flush(pos, col);
    let prof_chassis = prof_t0.elapsed().as_secs_f64() * 1000.0;
    // Its parts (acc_parts.rs, the director's Circuit with each device's token: Benjamin, 17
    // Dec): the cell window, the flank parts, the face panels, the ladder, and the conduits
    // between them with the device's medium in their glass. (They replace the cell's black
    // louvred square, the straight riser and manifold, and the lit plate lips.)
    let (bay_w, bay_h) = ((2.0 * hr + 6.0) as f32, (2.0 * hr + 6.0) as f32);
    let mut payoff = false;
    if p.boot.t > 0.0 {
        let sheet = crate::acc_parts::Sheet { seed: seed ^ (a.id as u64).wrapping_mul(0x9E37_79B9), tier: a.tier, levels: [0; 4] };
        let lay = crate::acc_parts::layout_for(&m.geo, sheet, ((bay_w / 2.0).round() as i32, bay_h as i32), pp.generation);
        let ctx = crate::acc_parts::Ctx {
            t: real_t,
            beat: beat_v as f64,
            fill: fill,
            running: heat > 0.02 && p.boot.mech > 0.5,
            heat,
            lc,
            lamp,
            since_stamp: dev.since_footfall().max(0.0),
            // (The ground's own colour, a step darker as a heap (the director's choices 9, 13).)
            fuel_c: ground_c(a, 0.85),
            // (A foot lands with each stride, the body a quarter stride (15 m: economy.toml's
            // step_m 60) on with each.)
            stamp_k: (a.walked / 15.0).floor().max(0.0) as u64,
            prime: if p.boot.t > 1e8 { 1e9 } else { p.boot.t - ap(&pp, "heart_to") },
            stage: 0,
            chain: 0,
            since_payoff: 1e9,
            lamp_clash: false,
            mpp: scr.mpp,
            finish,
            flow_k: crate::acc_devices::parts_lever()[0],
            cascade_k: crate::acc_devices::parts_lever()[1],
            token_k: crate::acc_devices::parts_lever()[2],
            wave_k: crate::acc_devices::parts_lever()[3],
            jet: a.jet as f64,
            spin: rotor_angle(a.id, real_t, 0.3 + 2.7 * a.jet as f64),
            stops: Vec::new(),
            relay_at: 0,
        };
        payoff = crate::acc_parts::payoff_now(&lay, ctx.stamp_k, ctx.since_stamp);
        let mut ras = Raster::new(scr, mid_s, p.angle as f32);
        let mut pl = Vec::new();
        crate::acc_parts::draw(&mut ras, &lay, &ctx, &mut pl);
        for ((x, y), r, c3, k) in pl {
            let (wx, wy) = to_world(x as f32, y as f32);
            lights.push((wx, wy, r, light_c(c3), k));
        }
        quads += ras.flush(pos, col);
    }
    let prof_parts = prof_t0.elapsed().as_secs_f64() * 1000.0;
    // Its delivery: the package falling, the shield breaking up.
    quads += draw_delivery(scr, to_screen, &p, a, now, pos, col, lights, puffs, ground);
    // The device: its heart, the core's contents, its crown, and what it
    // does to the world round it (once its heart has dropped into view).
    // (Drawn from the moment its legs are down, sitting in its cell.)
    if p.boot.heart > 0.02 || matches!(p.boot.legs, LegBoot::Stand) && p.boot.t > 0.0 {
        let mut o = crate::acc_devices::Out { pos: &mut *pos, col: &mut *col, lights: &mut *lights, smoke: &mut puffs.smoke, dust: &mut puffs.dust, fire: &mut puffs.fire, quads: 0 };
        crate::acc_devices::draw(&dev, &mut o);
        quads += o.quads;
    }
    if dft_sim::flag!("DFT_DRAWPROF") {
        let d = prof_t0.elapsed().as_secs_f64() * 1000.0;
        eprintln!("accsplit: legs {:.2} tendons+chassis {:.2} parts {:.2} delivery+device {:.2} ms", prof_legs, prof_chassis - prof_legs, prof_parts - prof_chassis, d - prof_parts);
    }
    // The cell's doors, in front: two armoured flaps hinged at its sides,
    // swinging down and out over 1.5 s before the heart is let down, then
    // back to nearly shut round its stalk; a seam of its light as they part.
    if p.boot.t > 0.0 {
        let (light1, heart1) = (ap(&pp, "light_to"), ap(&pp, "heart_to"));
        let t = p.boot.t;
        let open = smooth(((t - (light1 - 1.5)) / 1.5).clamp(0.0, 1.0));
        let close = smooth(((t - heart1 - 0.5) / 2.0).clamp(0.0, 1.0));
        let ang = (std::f64::consts::FRAC_PI_2 * 0.95 * open * (1.0 - 0.8 * close)) as f32;
        let mut ras = Raster::new(scr, mid_s, p.angle as f32);
        let len = bay_w / 2.0;
        for s in [-1.0f32, 1.0] {
            let hinge = -s * bay_w / 2.0;
            let (dx, dy) = (s * ang.cos(), -ang.sin());
            let n = len.ceil() as i32;
            for i in 0..=n {
                // (Four blocks thick, across the flap: its outer face lit,
                // ribbed every six blocks.)
                let (nx, ny) = (-dy * s, dx * s);
                for th in 0..4 {
                    let q = th as f32 - 1.5;
                    for sub in 0..2 {
                        let (x, y) = (hinge + dx * (i as f32 + 0.5 * sub as f32) + nx * q, dy * (i as f32 + 0.5 * sub as f32) + ny * q);
                        let c = if th == 3 { Metal::Light.lit(0.45, 0) } else if i % 6 == 0 { Metal::Bone.lit(0.35, 0) } else { Metal::Dark.lit(0.3, 0) };
                        ras.put(x.round(), y.round(), lin(c));
                    }
                }
            }
        }
        quads += ras.flush(pos, col);
        if open > 0.05 && close < 1.0 {
            let lc2 = tier_glow(a.tier, 0.3);
            lights.push((p.mid.0 - up.0 * 6.0, p.mid.1 - up.1 * 6.0, 50.0, [lc2[0] * 255.0, lc2[1] * 255.0, lc2[2] * 255.0], (1.2 * open * (1.0 - close)) as f32));
        }
    }
    // Lights: its glow on the ground and its belly, in the device's colour.
    let lcol = tier_glow(a.tier, 0.35);
    let lcol = [lcol[0] * 255.0, lcol[1] * 255.0, lcol[2] * 255.0];
    let li = if a.tier >= 4 { 0.25 } else { 0.55 + 0.6 * fill * (0.7 + 0.3 * beat_v) };
    // A pool of its light on the ground under it (the ground itself lit),
    // sliding with its swing, brightest at the bottom of each swing.
    let ride = ap(&pp, "ride");
    let ground = (p.mid.0 - up.0 * ride, p.mid.1 - up.1 * ride);
    let slide = (ride - hang) * p.swing;
    let gpool = (ground.0 + ca * slide * f as f64, ground.1 + sa * slide * f as f64);
    lights.push((gpool.0, gpool.1, 35.0, lcol, li * (0.5 + 0.9 * p.flare)));
    // (Its light on the belly over it and the legs' inner faces.)
    for &k in &[-20.0f32, 0.0, 20.0] {
        let b = to_world(k, 0.0);
        lights.push((b.0, b.1, 45.0, lcol, li * 0.45));
    }
    // Smoke from the stacks' mouths (the top vent block of each stack):
    // furnace soot chuffing with the beat, now and then a black belch;
    // fission steam; the later devices barely a breath.
    // (The stacks' own mouths; or the highest vent of each group above the
    // shoulder's deck. Grouping every vent, the core's glowing vents low in
    // the body counted as a stack, and fire and smoke came out of the
    // middle of the machine: Benjamin, 17 Dec.)
    let mut tops: Vec<(i32, i32)> = m.geo.stacks.clone();
    let deck = m.geo.shoulder.1;
    for &(x, y) in vents.iter().filter(|v| tops_empty_ok(&m.geo.stacks) && v.1 >= deck) {
        match tops.iter_mut().find(|t| (t.0 - x).abs() <= 6) {
            Some(t) => {
                if y > t.1 {
                    *t = (x, y);
                }
            }
            None => tops.push((x, y)),
        }
    }
    // (A last soot cough as it banks down: its first second going out.)
    // (At 2.5 s.)
    let cough = (2.3..3.0).contains(&since_out);
    // (The furnace lighting, at its wake and each time it relights (the director, 18 Dec: "a
    // whoomph of FIRE 2-3 out of the mouth on a stamp, then a SOOT puff from every stack 0.5 s
    // later").)
    let mech_now = p.boot.mech.clamp(0.0, 1.0) as f64;
    let lighting = if a.tier != 0 { -1.0 } else if p.boot.t < 1e8 { (mech_now - 0.45) / 0.2 * 0.6 } else { since_on };
    if (0.0..0.6).contains(&lighting) {
        let at = to_world(0.0, (m.geo.y0 + 2) as f32);
        let down = (-up.0 as f32, -up.1 as f32);
        puffs.fire.push(FirePuff { at, r: 4.0, fuel: 0.06, burn: 5.0, heat: 1300.0, vel: (down.0 * 14.0, down.1 * 14.0), dust: 0.0, soot: 0.01, room: 50.0, per_s: 12.0, keep: 8.0 });
        lights.push((at.0, at.1, 50.0, light_c(FIRE.0[2]), (1.6 * (1.0 - lighting / 0.6)) as f32));
    }
    let cough = cough || (0.5..1.0).contains(&lighting);
    if (heat > 0.3 || a.tier > 0) && p.boot.mech > 0.5 {
        // (A black belch now and then, and at each payoff of its chain: the stacks cough.)
        let belch = unit((now / 20.0).floor() as u64, a.id as u64) > 0.8 && (now / 20.0).fract() < 0.15 || payoff || cough;
        for &(x, y) in &tops {
            let (wx, wy) = to_world(x as f32, y as f32 + 1.0);
            match a.tier {
                0 => {
                    lights.push((wx, wy, 30.0, [255.0, 150.0, 70.0], 0.4 + 0.4 * beat_v));
                    puffs.smoke.push((wx, wy, -(f as f64) * 1.5, (0.2 + 0.45 * beat_v) * if belch { 2.0 } else { 1.0 }, if belch { 1.0 } else { 0.9 }, false));
                    // Its stacks' flame: rich, sooty fuel gas coming out
                    // hot and burning in the air over the mouth, with the
                    // beat; a belch a fat gout of it (a furnace's flue
                    // gas, fuel-rich: it burns where air mixes in).
                    let upv = (wx / wx.hypot(wy).max(1.0), wy / wx.hypot(wy).max(1.0));
                    // (A tongue from the mouth, puffing at about 0.6 a second
                    // (pool-fire puffing, the director's choice 11), each
                    // stack on its own beat; the belch a gout. As a steady
                    // 2-3.5 m pour it was a 50 m lump that held its shape:
                    // the critics, 17 Dec.)
                    let puff = (0.5 + 0.5 * ((now * 0.6 + 0.37 * x as f64) * std::f64::consts::TAU).sin()).powi(2) as f32;
                    // (From just over the mouth, rising fast: from the mouth
                    // itself its fire ran down the chimney and the hull.)
                    // (On sliders (Benjamin, 20 Dec: the flame "obscures the smokestacks,
                    // looks like a fireball, and blends poorly with the smoke"): `stack_fire_fuel`
                    // scales the fuel, `stack_fire_heat` its heat, `stack_fire_soot` the soot it
                    // leaves, `stack_fire_lift` how far over the mouth it starts (m),
                    // `stack_fire_rise` its speed up (m/s), `stack_fire_burn` how fast it burns.)
                    // (It shows how hard the economy burns (`burn_frac`, the share of its
                    // device's rate burnt this second): out under 1%, a full jet at full burn;
                    // flue gas leaves stacks this size at about 12-14 m/s at full burn (the
                    // accuracy critic, 20 Dec). From the lip, a narrow jet, not a ball floating
                    // over it (the art critic, 20 Dec: "set the lift to 0... a narrow fast jet").)
                    let hard = a.burn_frac.clamp(0.0, 1.0);
                    if hard < 0.01 && !belch {
                        continue;
                    }
                    let hard = hard.max(0.3);
                    let rise = crate::tune::screen("stack_fire_rise", 14.0) * (0.5 + 0.5 * hard as f64) * if belch { 0.75 } else { 1.0 };
                    let lift = crate::tune::screen("stack_fire_lift", 1.0);
                    let fuel_k = crate::tune::screen("stack_fire_fuel", 0.3) as f32 * hard;
                    let (wx, wy) = (wx + upv.0 * lift, wy + upv.1 * lift);
                    puffs.fire.push(FirePuff { at: (wx, wy), r: if belch { 2.0 } else { crate::tune::screen("stack_fire_r", 1.0) }, fuel: fuel_k * if belch { 0.05 } else { 0.004 + 0.02 * puff }, burn: crate::tune::screen("stack_fire_burn", 4.0) as f32, heat: crate::tune::screen("stack_fire_heat", 900.0) as f32, vel: ((upv.0 * rise) as f32, (upv.1 * rise) as f32), dust: 0.0, soot: crate::tune::screen("stack_fire_soot", 0.03) as f32, room: 60.0, per_s: 8.0, keep: 20.0 });
                }
                1 => puffs.smoke.push((wx, wy, -(f as f64) * 1.0, 0.4 + 0.3 * beat_v, 0.0, true)),
                // (Antimatter's horns: no plume at all: it burns nothing (the director's E39).)
                3 => {}
                _ => {}
            }
        }
    }
    // (The stamp's dust is the device module's, on the lever.)
    quads += couriers_at(scr, to_screen, a, pic, &to_world, up, now, lc, lamp, pos, col);
    // Its legs crashing down: dust at every foot; its mechanisms groaning
    // to life: steam from its joints.
    let (crash1, heart1) = (ap(&pp, "crash_to"), ap(&pp, "heart_to"));
    if (crash1..crash1 + 0.5).contains(&p.boot.t) {
        for f in p.feet {
            puffs.dust.push((f.0, f.1, 18.0));
        }
    }
    if (heart1..heart1 + 2.5).contains(&p.boot.t) {
        for k in [-30.0f32, -12.0, 12.0, 30.0] {
            let (wx, wy) = to_world(k, 4.0);
            puffs.smoke.push((wx, wy, k.signum() as f64 * 6.0, 0.7, 0.0, true));
        }
    }
    // (The black hole's dark flash on its own body too (the director's E40): as the front passes
    // the machine its every block drops to under half its light, held through the dark moment,
    // coming back as the disk lights.)
    if a.tier == 4 && p.boot.t < 1e8 && p.boot.heart >= 1.0 {
        let mech = p.boot.mech.clamp(0.0, 1.0) as f64;
        let f = if (0.265..0.4).contains(&mech) {
            0.42
        } else if mech >= 0.4 {
            0.42 + 0.58 * smooth(((mech - 0.4) / 0.6).min(1.0))
        } else {
            1.0
        } as f32;
        if f < 1.0 {
            for c in &mut col[col_start..] {
                c[0] *= f;
                c[1] *= f;
                c[2] *= f;
            }
        }
    }
    quads
}


/// Its couriers alone (`draw` draws them with the rest): for an Accumulator off the screen whose
/// couriers' lanes cross it (cull.rs: the lanes run hundreds of metres up to the storage ships,
/// and went with the machine as it left the window). Returns the blocks drawn.
#[allow(clippy::too_many_arguments)]
#[allow(dead_code)] // (The machine viewer has no use for it.)
pub fn draw_couriers(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, a: &dft_sim::swarm::AccView, seed: u64, yaw: Option<i32>, now: f64, lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    let p = pose(a, now);
    let pp = machines::params();
    let m = if yaw.is_some() { model_for_turns(seed, a.id as usize, a.tier) } else { model_for(seed, a.id as usize, a.tier) };
    let yi = (yaw.unwrap_or_else(|| api(&pp, "yaw")).clamp(-3, 3) + 3) as usize;
    let f = p.facing;
    let (ca, sa) = (p.angle.cos(), p.angle.sin());
    let up = (p.mid.0 / p.mid.0.hypot(p.mid.1).max(1.0), p.mid.1 / p.mid.0.hypot(p.mid.1).max(1.0));
    let lx = |x: f32| if f < 0.0 { -x - 1.0 } else { x };
    let to_world = |x: f32, y: f32| -> (f64, f64) {
        let (u, w) = (lx(x) as f64 + 0.5, y as f64 + 0.5);
        (p.mid.0 + u * ca - w * sa, p.mid.1 + u * sa + w * ca)
    };
    couriers_at(scr, to_screen, a, &m.chassis[yi], &to_world, up, now, lc, lamp, pos, col)
}

/// How far behind the first of a trip's six the last sets off, as a share of the trip, with 4%
/// to spare (the trip's view can come from a moment ahead of the frame drawn).
const LAG_MOST: f64 = (5.0 * 0.045 + 0.05) * 1.04 + 0.04;

/// The most of an Accumulator's courier trips drawn at once (six couriers each).
const COURIER_TRIPS_MOST: usize = 27;

/// A cargo ship (a storage drone in the mother swarm, storage.rs) as the Accumulators' fuel
/// couriers see it: its number, its hatch (the middle of its underside, world m), and the fuels
/// it carries (none listed: every fuel; the swarm's founding ship).
#[derive(Clone, Debug)]
pub struct CargoNow {
    pub id: u64,
    pub hatch: (f64, f64),
    pub fuels: Option<Vec<u16>>,
}

static CARGO: std::sync::Mutex<Vec<CargoNow>> = std::sync::Mutex::new(Vec::new());

/// The cargo ships this frame (storage.rs sets them; the machine viewer has none).
#[allow(dead_code)] // (The machine viewer never sets them.)
pub fn set_cargo(ships: Vec<CargoNow>) {
    *CARGO.lock().unwrap() = ships;
}

/// The cargo ship nearest `p` carrying fuel `el` (else the nearest of all): its number.
fn cargo_near(p: (f64, f64), el: u16) -> Option<u64> {
    let c = CARGO.lock().unwrap();
    let d = |s: &&CargoNow| (s.hatch.0 - p.0).hypot(s.hatch.1 - p.1);
    let carries = |s: &&CargoNow| s.fuels.as_ref().is_none_or(|f| f.contains(&el));
    c.iter().filter(carries).min_by(|a, b| d(a).total_cmp(&d(b))).or_else(|| c.iter().min_by(|a, b| d(a).total_cmp(&d(b)))).map(|s| s.id)
}

/// The mother swarm as drawn this frame (its middle angle, half its arc, its height, half its
/// thickness, whether a whole ring), set by swarmview.rs; none in the machine viewer.
static SWARM: std::sync::Mutex<Option<(f64, f64, f64, f64, bool)>> = std::sync::Mutex::new(None);

/// Where things coming from orbit start this frame (m from the body's middle: view `spawn_r`),
/// set by swarmview.rs; none in the machine viewer.
static SPAWN_R: std::sync::Mutex<Option<f64>> = std::sync::Mutex::new(None);

#[allow(dead_code)] // (The machine viewer never sets it.)
pub fn set_spawn_r(r: Option<f64>) {
    *SPAWN_R.lock().unwrap() = r;
}

#[allow(dead_code)] // (The machine viewer has no use for it.)
pub fn spawn_r() -> Option<f64> {
    *SPAWN_R.lock().unwrap()
}

#[allow(dead_code)] // (The machine viewer never sets it.)
pub fn set_swarm(s: Option<(f64, f64, f64, f64, bool)>) {
    *SWARM.lock().unwrap() = s;
}

/// A point inside the mother swarm over angle `a`, in the stretch of it drawn thick (clear of its
/// ragged ends, as swarmview's `thick_a`): where a courier with no ship to go to goes in.
fn swarm_point(a: f64) -> Option<(f64, f64)> {
    let (centre, half, alt, h, whole) = (*SWARM.lock().unwrap())?;
    let a0 = if whole {
        a
    } else {
        let keep = (half - 5.0 * h / alt.max(1.0)).max(0.15 * half);
        let d = (a - centre + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        centre + d.clamp(-keep, keep)
    };
    Some((a0.cos() * alt, a0.sin() * alt))
}

/// The hatch of the cargo ship nearest `p` (none if there is none).
pub fn cargo_nearest(p: (f64, f64)) -> Option<(f64, f64)> {
    let c = CARGO.lock().unwrap();
    c.iter().map(|s| s.hatch).min_by(|a, b| (a.0 - p.0).hypot(a.1 - p.1).total_cmp(&(b.0 - p.0).hypot(b.1 - p.1)))
}

/// Cargo ship `id`'s hatch now (none if it is gone).
fn cargo_hatch(id: u64) -> Option<(f64, f64)> {
    CARGO.lock().unwrap().iter().find(|s| s.id == id).map(|s| s.hatch)
}

/// A courier trip as the picture keeps it (Benjamin's rule, 21 Dec: "every courier must have a
/// discrete launch and landing point before you remove the sprite ... it's still an in game
/// object and needs to spawn and despawn reliably"): taken in when the picture first sees the
/// simulation's trip, everything about it fixed then, and drawn until its last courier lands,
/// whatever the simulation's list does meanwhile.
#[derive(Clone, Copy)]
struct BookTrip {
    up: bool,
    t0: f64,
    t1: f64,
    /// Drawn at all (at most COURIER_TRIPS_MOST in the air are), decided when it is taken in.
    drawn: bool,
    /// Going up: its storage ship (by seed) and the kind of cell it carries.
    ship: Option<(u64, u8)>,
    /// Coming down with fuel: the cargo ship it comes from (by number).
    cargo: Option<u64>,
    /// Where its far end (the ship's intake, or the cargo ship's hatch) was last: kept if that
    /// ship is gone, so its couriers still fly to and from a place.
    far: Option<(f64, f64)>,
}

/// Each Accumulator's courier trips, by trip (`trip_key`), and the time last drawn.
#[derive(Default)]
struct Book {
    trips: HashMap<u64, BookTrip>,
    prev: f64,
}

static BOOKS: std::sync::LazyLock<std::sync::Mutex<HashMap<u32, Book>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

/// A trip known by its own start and way (its place in the simulation's list changes as others
/// land).
fn trip_key(up: bool, t0: f64) -> u64 {
    (t0.to_bits() ^ if up { 0x5EED_0000 } else { 0 }).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 8
}

/// Accumulator `a`'s trips to draw now: the book brought up to date (new trips taken in, each
/// up trip given the ship nearest `export` then; trips whose couriers have all landed let go).
fn book_trips(a: &dft_sim::swarm::AccView, now: f64, export: (f64, f64)) -> Vec<(u64, BookTrip)> {
    let mut books = BOOKS.lock().unwrap();
    if books.len() > 64 {
        books.retain(|_, b| (now - b.prev).abs() < 120.0);
    }
    let book = books.entry(a.id).or_default();
    // (The clock gone back, a save loaded: none of them flew.)
    if now < book.prev - 0.5 {
        book.trips.clear();
    }
    book.prev = now;
    // (Every courier of a trip is in by its end: see LAG_MOST.)
    book.trips.retain(|_, t| now < t.t1);
    for &(up, t0, t1, el) in &a.trips {
        let kk = trip_key(up, t0);
        if now >= t1 || book.trips.contains_key(&kk) {
            continue;
        }
        let in_air = book.trips.values().filter(|t| t.drawn).count();
        // (Cells up to the storage ship nearest its export bay; fuel down from the cargo ship
        // nearest it carrying that fuel (Benjamin, 21 Dec: "the raw material delivery ships are
        // just spawning out in space ... These need to come from somewhere").)
        let ship = if up { crate::eships::ship_near(export).map(|(seed, _, kind)| (seed, kind)) } else { None };
        let cargo = if up { None } else { cargo_near(export, el) };
        if dft_sim::flag!("DFT_CARGODBG") {
            eprintln!("cargodbg: acc {} trip {} at {now:.1} s from {:?} to export ({:.0},{:.0}); cargo ships {:?}", a.id, if up { "up" } else { "down" }, cargo.and_then(cargo_hatch), export.0, export.1, CARGO.lock().unwrap().iter().map(|c| (c.hatch.0 as i64, c.hatch.1 as i64, c.fuels.as_ref().map(|f| f.len()))).collect::<Vec<_>>());
        }
        book.trips.insert(kk, BookTrip { up, t0, t1, drawn: in_air < COURIER_TRIPS_MOST, ship, cargo, far: None });
    }
    // Each trip's far end now (kept where it was last if its ship is gone).
    for t in book.trips.values_mut() {
        let now_at = match (t.ship, t.cargo) {
            (Some((seed, _)), _) => crate::eships::intake_of(seed),
            (_, Some(id)) => cargo_hatch(id),
            _ => None,
        };
        if now_at.is_some() {
            t.far = now_at;
        }
    }
    let mut out: Vec<(u64, BookTrip)> = book.trips.iter().filter(|(_, t)| t.drawn).map(|(&k, &t)| (k, t)).collect();
    out.sort_unstable_by(|x, y| x.1.t0.total_cmp(&y.1.t0).then(x.0.cmp(&y.0)));
    out
}

/// The far ends of Accumulator `acc`'s courier trips under way: the storage ships they fly up
/// to and the cargo ships they come down from.
pub fn trip_ends(acc: u32) -> Vec<(f64, f64)> {
    let books = BOOKS.lock().unwrap();
    let Some(b) = books.get(&acc) else { return Vec::new() };
    b.trips.values().filter_map(|t| t.far).collect()
}

/// The couriers, from its chassis picture `pic` placed by `to_world`, `up` away from the body's
/// middle.
#[allow(clippy::too_many_arguments)]
fn couriers_at(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, a: &dft_sim::swarm::AccView, pic: &Pic, to_world: &dyn Fn(f32, f32) -> (f64, f64), up: (f64, f64), now: f64, lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    let mut quads = 0;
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
    // (Cells go up to an energy storage ship's belly valve, cruising over the swarm (eships.rs;
    // Benjamin, 20 Dec: "couriers come from and drop off at these ships"), packed as the kind
    // the swarm makes then.)
    // (The trips from the picture's own book of them (`book_trips`): each known by its own start,
    // not its place in the list (the simulation moves its last trip into the place of one that
    // lands, and that trip's couriers, their lanes and timing drawn from the place, jumped
    // sideways mid-flight), its ship picked once (picked afresh each frame as the nearest, every
    // courier in the air switched ship as the ships roamed past one another), and kept until it
    // lands. Benjamin, 21 Dec: couriers that "blink in and out of existence".)
    for (kk, bt) in book_trips(a, now, export) {
        let (goes_up, t0, t1) = (bt.up, bt.t0, bt.t1);
        // (A trip's six strung out one behind another, all of them inside the trip's own time:
        // the five behind the first, up to 28% of the way short when the trip ended, vanished
        // round the ship. Benjamin, 21 Dec: "the bays fill up ... and then fuel-delivering ones
        // around it disappear".)
        let lag_of = |i: u64| i as f64 * 0.045 + unit(kk.wrapping_mul(13) + i, 7) * 0.05;
        let low = if goes_up { export } else { intake };
        let lane = (if goes_up { 1.0 } else { -1.0 }) * (14.0 + 10.0 * unit(kk, 3));
        // (Its far end: going up, its storage ship's intake just inside the belly valve; coming
        // down, its cargo ship's hatch; with neither ever known (no ships yet, the machine viewer),
        // the mother swarm over it.)
        let ship = bt.ship.and_then(|(_, kind)| bt.far.map(|d| (d, kind)));
        // (With neither ship, into the mother swarm where it is drawn thick: Benjamin's rule, 21
        // Dec, nothing goes nowhere; straight up past its ends was open sky.)
        let high = match bt.far {
            Some(d) => d,
            None => match swarm_point(up.1.atan2(up.0)) {
                Some((x, y)) => (x + side_dir.0 * lane, y + side_dir.1 * lane),
                None => (up.0 * a.mother_r + side_dir.0 * lane * 3.0, up.1 * a.mother_r + side_dir.1 * lane * 3.0),
            },
        };
        // (The first of a trip's six reaching the belly valve opens it and blooms the ship's
        // floor: the cinematic critic, 20 Dec.)
        if ship.is_some() {
            let t_in = t0 + (t1 - t0).max(1e-3) * (1.0 + lag_of(0)) / (1.0 + LAG_MOST);
            if (0.0..2.0).contains(&(now - t_in)) {
                crate::eships::acc_arrival(high, t_in);
            }
        }
        for i in 0..6u64 {
            let lag = lag_of(i);
            let mut s = ((now - t0) / (t1 - t0).max(1e-3) * (1.0 + LAG_MOST) - lag).clamp(0.0, 1.0);
            if s <= 0.0 || s >= 1.0 {
                continue;
            }
            if !goes_up {
                s = 1.0 - s;
            }
            // (Going up, quickening into the valve rather than slowing to a hover under it, where
            // they bunched up.)
            let e = if goes_up && ship.is_some() { s * s } else { smooth(s) };
            let (x, y) = (low.0 + (high.0 - low.0) * e, low.1 + (high.1 - low.1) * e);
            let jitter = 4.0 * unit(kk.wrapping_mul(7) + i, 9) - 2.0;
            let wind = (s * std::f64::consts::PI).sin() * (lane + jitter) * (now * 0.7 + (kk % 997) as f64 * 1.3 + i as f64 * 0.6).sin();
            let (mut wx, mut wy) = (x + side_dir.0 * wind, y + side_dir.1 * wind);
            if !goes_up && s < 0.08 {
                let ang = now * 2.0 + i as f64 * 1.1;
                wx += ang.cos() * 5.0;
                wy += ang.sin() * 3.0;
            }
            let sp = to_screen(wx, wy);
            let dir = if goes_up { (up.0 as f32, up.1 as f32) } else { (-up.0 as f32, -up.1 as f32) };
            crate::machines::draw_courier(scr, sp, (kk as u32).wrapping_add(i as u32 * 7) ^ 0xACC, dir, lc, lamp, pos, col);
            let mut r2 = Raster::new(scr, sp, 0.0);
            if goes_up {
                crate::eships::put_cell(&mut r2, ship.map_or(0, |s| s.1), now, kk << 4 ^ i, dir);
            } else {
                for (ux, uy) in [(0.0f32, -1.0f32), (1.0, -1.0), (0.0, -2.0), (1.0, -2.0)] {
                    let g = unit(kk << 8 ^ i ^ (ux as u64) << 3 ^ (uy.abs() as u64), 0x0E) as f32;
                    r2.put(ux - 0.5, uy, lin([0.52 + 0.1 * g, 0.4 + 0.08 * g, 0.27 + 0.05 * g]));
                }
            }
            quads += r2.flush(pos, col);
        }
    }
    quads
}

/// The legs' numbers (data/machines.toml `[accumulator]`, the art
/// director's buttress and column, 17 Dec).
struct LegNumbers {
    hip_out_x: f32,
    hip_out_y: f32,
    hip_in_x: f32,
    hip_in_y: f32,
    thigh_out: f32,
    shin_out: f32,
    thigh_in: f32,
    shin_in: f32,
    meta_out: f32,
    meta_in: f32,
    thigh_w: f32,
    waist_w: f32,
    in_w: f32,
    reach: f32,
    foot_w: f32,
    foot_h: f32,
    toe: f32,
    wave_m: f32,
    wave_len: f32,
    wave_hz: f32,
    link_m: f32,
}

impl LegNumbers {
    fn read(p: &Params) -> LegNumbers {
        let g = |k: &str| ap(p, k) as f32;
        LegNumbers {
            hip_out_x: g("hip_out_x"),
            hip_out_y: g("hip_out_y"),
            hip_in_x: g("hip_in_x"),
            hip_in_y: g("hip_in_y"),
            thigh_out: g("thigh_out").max(4.0),
            shin_out: g("shin_out").max(4.0),
            thigh_in: g("thigh_in").max(4.0),
            shin_in: g("shin_in").max(4.0),
            meta_out: g("meta_out").max(1.0),
            meta_in: g("meta_in").max(1.0),
            thigh_w: g("thigh_w"),
            waist_w: g("waist_w"),
            in_w: g("in_w"),
            reach: g("reach").clamp(0.5, 0.99),
            foot_w: g("foot_w"),
            foot_h: g("foot_h").max(1.0),
            toe: g("toe").max(0.0),
            wave_m: g("wave_m").max(0.0),
            wave_len: g("wave_len"),
            wave_hz: g("wave_hz"),
            link_m: g("link_m"),
        }
    }
}

/// A leg's stage in waking from its delivery (`Boot`): folded round the
/// thorax with its segments telescoped, unfurling (0 to 1: the femur first,
/// then the tibia, then the metatarsus, each opening upward and drawing out
/// to its length), crashing down (0 to 1, gathering speed) onto the stance,
/// or standing (None).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LegBoot {
    Stand,
    Folded,
    Unfurl(f32),
    Crash(f32),
}

impl LegBoot {
    /// The leg's joints (hip, knee, ankle, sole) as this stage has them,
    /// from the standing ones.
    fn steer(&self, p: [(f32, f32); 4], up: (f32, f32), out: (f32, f32)) -> [(f32, f32); 4] {
        if *self == LegBoot::Stand {
            return p;
        }
        use std::f32::consts::PI;
        // (Angles in the plane of `out` and `up`: 0 straight out, up
        // positive.)
        let ang = |a: (f32, f32), b: (f32, f32)| {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            (dx * up.0 + dy * up.1).atan2(dx * out.0 + dy * out.1)
        };
        let len = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
        let stand = [ang(p[0], p[1]), ang(p[1], p[2]), ang(p[2], p[3])];
        let lens = [len(p[0], p[1]), len(p[1], p[2]), len(p[2], p[3])];
        // (Benjamin, 18 Dec: "fix the leg deployment. they can even be stored inside the body and
        // extend outward almost straight up so they dont' intersect the ground, then curl downward
        // and lifts itsefl up": stored (a stub at the hip, inside the body), then run out almost
        // straight up like a hose, then curling down from the tip, the foot first.)
        let folded = [84f32.to_radians(), 86f32.to_radians(), 88f32.to_radians()];
        let upright = [80f32.to_radians(), 85f32.to_radians(), 88f32.to_radians()];
        let raised = [68f32.to_radians(), 18f32.to_radians(), -62f32.to_radians()];
        let lerp_a = |a: f32, b: f32, t: f32| {
            let d = (b - a + PI).rem_euclid(2.0 * PI) - PI;
            a + d * t
        };
        let smooth = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let (angs, scale): ([f32; 3], [f32; 3]) = match *self {
            LegBoot::Folded => (folded, [0.05; 3]),
            LegBoot::Unfurl(u) => {
                // (Out of the body straight up, growing like a hose over the first 60%...)
                let grow = 0.05 + 0.95 * smooth(u / 0.6);
                // (...then curling over as one smooth curve, the bend growing toward the tip like a
                // hose's, never segment by segment (Benjamin, 18 Dec: turned one at a time "they
                // end up looking like a bracket").)
                let c = smooth((u - 0.6) / 0.4);
                let curl = |i: usize| -> f32 {
                    // (Each segment's bend a share of the whole: 1, 3, 5 of 9, so the curve tightens
                    // evenly toward the foot.)
                    let share = [1.0f32, 4.0, 9.0][i] / 9.0;
                    upright[i] - c * share * (upright[2] - raised[2])
                };
                ([curl(0), curl(1), curl(2)], [grow; 3])
            }
            LegBoot::Crash(c) => {
                let k = c * c;
                ([lerp_a(raised[0], stand[0], k), lerp_a(raised[1], stand[1], k), lerp_a(raised[2], stand[2], k)], [1.0; 3])
            }
            LegBoot::Stand => (stand, [1.0; 3]),
        };
        let dir = |a: f32| (out.0 * a.cos() + up.0 * a.sin(), out.1 * a.cos() + up.1 * a.sin());
        let mut q = [p[0]; 4];
        for i in 0..3 {
            let d = dir(angs[i]);
            q[i + 1] = (q[i].0 + d.0 * lens[i] * scale[i], q[i].1 + d.1 * lens[i] * scale[i]);
        }
        q
    }
}

/// How a leg is moving this moment, for its segments' own motion: its
/// foot's velocity (m/s, the chassis frame), how high it is lifted (a share
/// of the lift), the seconds since the last foot came down, and whether it
/// was this one.
pub struct LegMotion {
    pub vel: (f32, f32),
    pub lifted: f32,
    pub since_fall: f32,
    pub this_fell: bool,
    /// The game's time (s), for the wave running down it.
    pub t: f32,
}

/// One leg, in metres from the chassis's anchor, a harvestman's (Benjamin,
/// 17 Dec: "make each segment indepentent on the legs so the movement is
/// [not] so stiff and unnatural, like fits and jerks. establish a wider
/// stance, closer to a daddy longlegs"): a femur rising steeply from the hip
/// to a knee riding high, a long tibia falling to the ankle, a thin
/// metatarsus to the foot. Each segment moves on its own: the metatarsus
/// trails the foot's swing and straightens as it plants; the knee rises
/// ahead of a lift and bounces, damped, after each stamp (the leg that
/// landed most), its own phase in every leg; the bend always outward and
/// never straight (asked for more reach, the segments stretch). Plates with a
/// lit lip, bone knobs at the joints, a small pad and bone toes.
#[allow(clippy::too_many_arguments)]
fn draw_one_leg(ras: &mut Raster, n: &LegNumbers, leg: usize, outer: bool, far: bool, hip: (f32, f32), foot: (f32, f32), up: (f32, f32), out: (f32, f32), folded: f32, mo: &LegMotion, boot: &LegBoot, gl: Option<&dyn Fn((f32, f32)) -> (f32, f32)>) {
    let world_up = up;
    let shade = if far { -1 } else { 0 };
    let dim = if far { 0.72 } else { 0.86 };
    let lin_d = |c: [f32; 3]| lin([c[0] * dim, c[1] * dim, c[2] * dim]);
    let wk = if outer { 1.0 } else { n.in_w };
    let (thigh0, shin0, meta) = if outer { (n.thigh_out, n.shin_out, n.meta_out) } else { (n.thigh_in, n.shin_in, n.meta_in) };
    let fh = n.foot_h * (1.0 - folded);
    let sole = (foot.0 + up.0 * fh, foot.1 + up.1 * fh);
    // The metatarsus: up from the foot and a little in, leaning back from
    // the foot's way as it swings (dragged through the air), easing upright
    // as it plants.
    // (A near-vertical column, lifted or planted: no lean dragged by its swing, which curled the
    // foot up like an elephant's trunk (Benjamin, 18 Dec).)
    let back = 0.0f32;
    let (mx, my) = (up.0 * 0.99 - out.0 * 0.12 - mo.vel.0 * back, up.1 * 0.99 - out.1 * 0.12 - mo.vel.1 * back);
    let ml = mx.hypot(my).max(1e-3);
    let ankle_col = (sole.0 + mx / ml * meta, sole.1 + my / ml * meta);
    // (Lifted, the lower leg continues the shin's line, knee high, instead of hanging plumb under
    // a leg reaching out flat, which hooked its end like a trunk (Benjamin, 18 Dec: "the feet work
    // like an elephant trunk and turns at steep angles"); it turns upright as it lowers to stamp.)
    let line_w = {
        let q = ((mo.lifted - 0.25) / 0.45).clamp(0.0, 1.0);
        q * q * (3.0 - 2.0 * q)
    };
    let ankle = if line_w > 0.0 {
        let (th, lo) = (thigh0, shin0 + meta);
        let (ddx, ddy) = (sole.0 - hip.0, sole.1 - hip.1);
        let dd = ddx.hypot(ddy).max(1e-3);
        let d2 = dd.min(th + lo - 0.5).max((lo - th).abs() + 0.5);
        let a = (th * th + d2 * d2 - lo * lo) / (2.0 * d2);
        let h = (th * th - a * a).max(0.0).sqrt();
        let (vx, vy) = (ddx / dd, ddy / dd);
        let kside = if out.0 * up.1 - out.1 * up.0 >= 0.0 { 1.0f32 } else { -1.0 };
        let kn = (hip.0 + vx * a - vy * h * kside, hip.1 + vy * a + vx * h * kside);
        let f = shin0 / lo;
        let al = (kn.0 + (sole.0 - kn.0) * f, kn.1 + (sole.1 - kn.1) * f);
        (ankle_col.0 + (al.0 - ankle_col.0) * line_w, ankle_col.1 + (al.1 - ankle_col.1) * line_w)
    } else {
        ankle_col
    };
    let (dx, dy) = (ankle.0 - hip.0, ankle.1 - hip.1);
    let dist = dx.hypot(dy).max(1e-3);
    // (Stretched when the foot is far, and drawn in like a hose when it is near (the foot lifted
    // high), down to 60%, instead of folding at a steep knee (Benjamin, 18 Dec: "turns at steep
    // angles"; "extend the legs ... like an extendable hose").)
    let st = (dist / (n.reach * (thigh0 + shin0))).max(1.0 - 0.4 * mo.lifted.clamp(0.0, 1.0));
    let (thigh, shin) = (thigh0 * st, shin0 * st);
    let d = dist.max((shin - thigh).abs() + 0.5);
    let a1 = (thigh * thigh + d * d - shin * shin) / (2.0 * d);
    let hgt = (thigh * thigh - a1 * a1).max(0.0).sqrt();
    let (ux, uy) = (dx / dist, dy / dist);
    let (nx, ny) = (-uy, ux);
    // (The knee above the line from hip to ankle, always, a harvestman's: it
    // flipped below it, legs hanging in loops through the rock, when the
    // feet stood higher than the hips, in its crater. Out breaks the tie
    // only where the line is near upright.)
    // (One side for each leg, always: by the leg's own side of the body,
    // never by where the line points. Chosen each frame by which side was
    // up, the knee flipped as the line passed upright and the leg looked
    // reversed (Benjamin, 17 Dec: "never flip the leg segment sprites
    // either. if the angle changes beyond the vertical axis, parts of the
    // leg look like that's in reverse").)
    let ks = if out.0 * up.1 - out.1 * up.0 >= 0.0 { 1.0f32 } else { -1.0 };
    let _ = (nx * up.0 + ny * up.1, nx * out.0 + ny * out.1);
    let mut knee = (hip.0 + ux * a1 + nx * hgt * ks, hip.1 + uy * a1 + ny * hgt * ks);
    // (The knee's own motion: up ahead of the lift; a damped bounce after a
    // stamp, each leg at its own phase, the leg that landed the most.)
    let lead = 8.0 * mo.lifted;
    // (From rest at the footfall, each leg a beat after the last, so nothing
    // jumps.)
    let since = (mo.since_fall - leg as f32 * 0.06).max(0.0);
    let k = (-since / 0.7).exp() * if mo.this_fell { 1.0 } else { 0.45 };
    let bounce = 2.2 * k * (since * 13.0).sin();
    knee = (knee.0 + up.0 * (lead + bounce), knee.1 + up.1 * (lead + bounce));
    // (Waking from its delivery, its segments are steered: folded round
    // its thorax, unfurling one by one upward, crashing down to the stance.)
    let [_, knee, ankle, sole] = boot.steer([hip, knee, ankle, sole], up, out);
    // The foot's own up: along the leg's end in the air, the ground's up as
    // it plants (Benjamin, 17 Dec: the toes "angled funny" as the legs
    // unfolded), eased between.
    let grounded = match *boot {
        LegBoot::Stand => 1.0 - (mo.lifted * 3.0).clamp(0.0, 1.0),
        LegBoot::Crash(c) => c.powi(4),
        _ => 0.0,
    };
    let (ex, ey) = (ankle.0 - sole.0, ankle.1 - sole.1);
    let el = ex.hypot(ey).max(1e-3);
    let (px, py) = (ex / el + (up.0 - ex / el) * grounded, ey / el + (up.1 - ey / el) * grounded);
    let pl = px.hypot(py).max(1e-3);
    let pad_up = (px / pl, py / pl);
    let foot = (sole.0 - pad_up.0 * fh, sole.1 - pad_up.1 * fh);
    // The leg as a snake (Benjamin, 17 Dec: "The legs should be like snakes,
    // not segments. what's why we made each little piece independently
    // movable"): one smooth curve through hip, knee, ankle and foot (no
    // joints to see), made of many small scale plates, each lying on the
    // curve where it is; a wave running down it from the hip, strongest
    // mid-leg, nothing at the hip or the foot (so the foot stays where it
    // stands), stronger as the leg swings and after a stamp.
    let pts = [hip, knee, ankle, sole];
    let ext = |a: (f32, f32), b: (f32, f32)| (2.0 * a.0 - b.0, 2.0 * a.1 - b.1);
    let ctrl = [ext(hip, knee), hip, knee, ankle, sole, ext(sole, ankle)];
    let cr = |p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), u: f32| {
        let (u2, u3) = (u * u, u * u * u);
        let f = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (-a + c) * u + (2.0 * a - 5.0 * b + 4.0 * c - d) * u2 + (-a + 3.0 * b - 3.0 * c + d) * u3);
        (f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1))
    };
    let _ = pts;
    // (Sampled finely, then laid out by its length.)
    let mut path: Vec<(f32, f32)> = Vec::with_capacity(600);
    for i in 0..3 {
        for k in 0..120 {
            path.push(cr(ctrl[i], ctrl[i + 1], ctrl[i + 2], ctrl[i + 3], k as f32 / 120.0));
        }
    }
    path.push(sole);
    bend_leg(&mut path, leg, ks, mo);
    let mut acc = vec![0.0f32; path.len()];
    for i in 1..path.len() {
        acc[i] = acc[i - 1] + (path[i].0 - path[i - 1].0).hypot(path[i].1 - path[i - 1].1);
    }
    let total = acc[acc.len() - 1].max(1.0);
    let at = |s: f32| -> ((f32, f32), (f32, f32)) {
        let i = acc.partition_point(|&a| a < s).clamp(1, path.len() - 1);
        let (a0, a1) = (acc[i - 1], acc[i]);
        let k = if a1 > a0 { (s - a0) / (a1 - a0) } else { 0.0 };
        let p = (path[i - 1].0 + (path[i].0 - path[i - 1].0) * k, path[i - 1].1 + (path[i].1 - path[i - 1].1) * k);
        let (dx, dy) = (path[i].0 - path[i - 1].0, path[i].1 - path[i - 1].1);
        let l = dx.hypot(dy).max(1e-4);
        (p, (dx / l, dy / l))
    };
    // (Only the lifted leg ripples: planted legs flex (the knee's bounce after a stamp) but never slither (Benjamin, 20 Dec).)
    let swing_amp = n.wave_m * 1.15 * mo.lifted.clamp(0.0, 1.0);
    let lambda = n.wave_len.max(5.0);
    let phase = leg as f32 * 1.9;
    let link = n.link_m.max(1.0);
    // (The leg's colours worked out once a call: six kinds of block by eight grains, each
    // already linear; worked out per block, with a hash each, the legs were 3.9 of the
    // Accumulator's 5 ms a frame (the performance critic, 17 Dec, measured).)
    let lut: Vec<[f32; 4]> = (0..6 * 8)
        .map(|k| {
            let (kind, gi) = (k / 8, k % 8);
            let g = (gi as f32 + 0.5) / 8.0;
            lin_d(match kind {
                0 => Metal::Dark.rgb(0.3),
                1 => Metal::Light.lit(g, shade + 1),
                2 => Metal::Strut.lit(g, shade + 1),
                3 => Metal::Dark.rgb(0.5),
                4 => Metal::Armour.lit(g, shade + 1),
                _ => Metal::Armour.lit(g, shade),
            })
        })
        .collect();
    // (A sample every 0.6 m along it: at 0.35 every block was laid about three times. Zoomed out,
    // where a drawn cell is several metres, a sample and a column every 0.6 cells: the same
    // picture for a fraction of the blocks (the performance pass, 18 Dec: many Accumulators as
    // scenery).)
    // (DFT_ACC_LEGLOD=0: every 0.6 m whatever the zoom, to measure against.)
    let gm = if std::env::var("DFT_ACC_LEGLOD").as_deref() == Ok("0") { 1.0 } else { ras.grid().max(1.0) };
    // (DFT_ACC_LEGSTEP: the step close in, to compare.)
    let step0: f32 = std::env::var("DFT_ACC_LEGSTEP").ok().and_then(|v| v.parse().ok()).unwrap_or(0.6);
    // (Samples at fixed places along the leg from the hip, the last at the foot: spread evenly over
    // its length, every one slid as the leg stretched, and the cells they fell in changed colour
    // frame by frame (Benjamin, 20 Dec: the legs "flash and shimmer").)
    // (DFT_ACC_LEGNEAR=0: the old way, samples spread evenly and the later winning, to compare.)
    let near = std::env::var("DFT_ACC_LEGNEAR").as_deref() != Ok("0");
    let step = if near { step0 * gm } else { total / (total / (step0 * gm)).ceil() };
    let steps = if near { (total / step).floor() as i32 + 1 } else { (total / step).round() as i32 };
    // (Each leg over the ones before it; within it, each cell from the sample nearest its middle.)
    ras.next_layer();
    for i in 0..=steps {
        let s = (i as f32 * step).min(total);
        let (c, tng) = at(s);
        let nrm = (-tng.1, tng.0);
        let env = (std::f32::consts::PI * s / total).sin();
        let wave = swing_amp * env * (std::f32::consts::TAU * s / lambda - mo.t * n.wave_hz * std::f32::consts::TAU + phase).sin();
        let c = (c.0 + nrm.0 * wave, c.1 + nrm.1 * wave);
        // (Tapering from the hip to the foot, a scale's swell along each.)
        let q = s / total;
        let in_link = (s % link) / link;
        let wdt = ((n.thigh_w * (1.0 - q).powf(0.8) + n.waist_w * q) * (0.9 + 0.2 * (std::f32::consts::PI * in_link).sin())) * wk;
        let kw = (wdt / (2.0 * gm)).ceil().max(1.0) as i32;
        // (Its lit face on the leg's own top side, fixed to the leg: by
        // which side faced up it swapped as the leg passed upright.)
        let lit_side = ks;
        let gap = in_link > 0.9;
        let lip = in_link < 0.12;
        let li = (s / link) as u32;
        for j in -kw..=kw {
            let o = j as f32 * (wdt / (2.0 * kw.max(1) as f32));
            // (A cheap grain per plate and column.)
            let mut hsh = li.wrapping_mul(0x9E37_79B1) ^ ((j + 32) as u32).wrapping_mul(0x85EB_CA6B) ^ (leg as u32).wrapping_mul(0xC2B2_AE35);
            hsh ^= hsh >> 15;
            hsh = hsh.wrapping_mul(0x2C1B_3C6D);
            hsh ^= hsh >> 12;
            let gi = (hsh & 7) as usize;
            let edge = j.abs() == kw;
            let toward = j as f32 * lit_side > 0.0;
            let kind = if gap {
                0
            } else if lip && toward {
                1
            } else if edge && toward {
                2
            } else if edge {
                3
            } else if toward {
                4
            } else {
                5
            };
            if near {
                ras.put_at(c.0 + nrm.0 * o, c.1 + nrm.1 * o, lut[kind * 8 + gi]);
            } else {
                ras.put((c.0 + nrm.0 * o).floor(), (c.1 + nrm.1 * o).floor(), lut[kind * 8 + gi]);
            }
        }
    }
    // The pad: small, faceted, bone toes biting into the ground (curled in,
    // in the air).
    ras.next_layer();
    let up = pad_up;
    let side = (up.1, -up.0);
    let fw = n.foot_w * wk;
    let rows = fh.max(1.0) as i32;
    for kk in 0..=rows {
        let w = fw / 2.0 * (1.0 - 0.35 * kk as f32 / rows as f32);
        let nw = w.ceil() as i32;
        for j in -nw..=nw {
            let (x, y) = (foot.0 + side.0 * j as f32 + up.0 * kk as f32, foot.1 + side.1 * j as f32 + up.1 * kk as f32);
            let edge = j.abs() == nw || kk == rows;
            ras.put(x.floor(), y.floor(), lin_d(if edge { Metal::Bone.lit(0.5, shade) } else { Metal::Armour.lit(0.4, shade) }));
        }
    }
    // The claw (Benjamin, 20 Dec: "the feet themselves should be larger claws whose toes also rest
    // evenly on the surface in wherever would be most secure"): talons arching out from the pad,
    // each tip set on the ground where it is most level with the pad (of a few places along its
    // reach, the one nearest the pad's own height), biting in a little; in the air, curled in under
    // the foot. `acc_toes` talons, `acc_toe_len` m long.
    if n.toe > 0.0 {
        ras.next_layer();
        let toes = (crate::tune::screen("acc_toes", 4.0).round() as i32).clamp(2, 6);
        let tl = crate::tune::screen("acc_toe_len", 9.0) as f32 * wk;
        let gm = ras.grid().max(1.0);
        let wu = world_up;
        let ws = (wu.1, -wu.0);
        for ti in 0..toes {
            let u = ti as f32 / (toes - 1) as f32 * 2.0 - 1.0;
            let sg = if u >= 0.0 { 1.0 } else { -1.0 };
            let root = (foot.0 + side.0 * u * fw * 0.42 + up.0 * 0.8, foot.1 + side.1 * u * fw * 0.42 + up.1 * 0.8);
            // (On the ground: out along the ground's level, the spot of three most level with
            // the pad.)
            let reach = fw * 0.5 * u.abs() + tl * (0.55 + 0.35 * u.abs());
            let mut best = (f32::MAX, root);
            for k in [0.8f32, 1.0, 1.2] {
                let along = sg * reach * k;
                let over = (foot.0 + ws.0 * along + wu.0 * 12.0, foot.1 + ws.1 * along + wu.1 * 12.0);
                let g = gl.map_or((foot.0 + ws.0 * along, foot.1 + ws.1 * along), |f| f(over));
                let dh = ((g.0 - foot.0) * wu.0 + (g.1 - foot.1) * wu.1).abs() + 0.15 * (k - 1.0).abs() * tl;
                if dh < best.0 {
                    best = (dh, g);
                }
            }
            let bite = (best.1 .0 - wu.0 * 0.6, best.1 .1 - wu.1 * 0.6);
            // (In the air: hooked in under the foot.)
            let hook = (foot.0 + side.0 * u * fw * 0.2 - up.0 * tl * 0.55, foot.1 + side.1 * u * fw * 0.2 - up.1 * tl * 0.55);
            let g = grounded.clamp(0.0, 1.0);
            let tip = (hook.0 + (bite.0 - hook.0) * g, hook.1 + (bite.1 - hook.1) * g);
            // (Its knuckle arched up over the line, a talon's curve.)
            let kn = (root.0 + (tip.0 - root.0) * 0.4 + up.0 * tl * 0.3, root.1 + (tip.1 - root.1) * 0.4 + up.1 * tl * 0.3);
            let len = (kn.0 - root.0).hypot(kn.1 - root.1) + (tip.0 - kn.0).hypot(tip.1 - kn.1);
            let steps = (len / (0.5 * gm)).ceil().max(2.0) as i32;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let b = |a: f32, m: f32, c: f32| (1.0 - t) * (1.0 - t) * a + 2.0 * (1.0 - t) * t * m + t * t * c;
                let c = (b(root.0, kn.0, tip.0), b(root.1, kn.1, tip.1));
                let d = (2.0 * (1.0 - t) * (kn.0 - root.0) + 2.0 * t * (tip.0 - kn.0), 2.0 * (1.0 - t) * (kn.1 - root.1) + 2.0 * t * (tip.1 - kn.1));
                let dl = d.0.hypot(d.1).max(1e-3);
                let nr = (-d.1 / dl, d.0 / dl);
                let w = 2.4 * (1.0 - t) + 0.5 * t;
                let kw = (w / (2.0 * gm)).ceil().max(1.0) as i32;
                for j in -kw..=kw {
                    let o = j as f32 * (w / (2.0 * kw as f32));
                    let tone = if t > 0.8 {
                        Metal::Bone.lit(0.75, shade)
                    } else if j == kw {
                        Metal::Bone.lit(0.5, shade)
                    } else if j == -kw {
                        Metal::Dark.rgb(0.35)
                    } else {
                        Metal::Armour.lit(0.45, shade)
                    };
                    ras.put_at(c.0 + nr.0 * o, c.1 + nr.1 * o, lin_d(tone));
                }
            }
        }
    }
}

/// Bends along a leg (Benjamin, 20 Dec: "add more bend to them in general. they seem to only
/// really have one joint and over 70 percent of the leg looks straight. The legs should work like
/// independent snakelike appendages but attempting to maintain the current stance while trying to
/// seek out a new foothold"): two and three half-waves laid over its line, slow and each leg on its
/// own clock, pinned at the hip and easing out before the foot so a planted foot stays planted;
/// lifted, more of them and quicker, its end feeling about. `acc_leg_bend` scales them.
fn bend_leg(path: &mut [(f32, f32)], leg: usize, ks: f32, mo: &LegMotion) {
    let k = crate::tune::screen("acc_leg_bend", 1.0) as f32;
    let n = path.len();
    if k <= 0.0 || n < 3 {
        return;
    }
    let mut acc = vec![0.0f32; n];
    for i in 1..n {
        acc[i] = acc[i - 1] + (path[i].0 - path[i - 1].0).hypot(path[i].1 - path[i - 1].1);
    }
    let total = acc[n - 1].max(1.0);
    let seek = mo.lifted.clamp(0.0, 1.0);
    let ph = leg as f32 * 2.3;
    let t = mo.t;
    // (Planted, its bends are its own and still: flexed, never slithering (Benjamin, 20 Dec: "the
    // legs should not undulate if anchored to the ground, only the leg seeking a new foothold.
    // other legs can flex and tilt, but not slither about"). Lifted, they come alive, faded in by
    // the lift, never by quickening a clock (a clock sped up by how high the foot is jumped as it
    // rose).)
    let still2 = 0.6 * ph.sin() + 0.4 * (ph * 1.7).sin() + 0.35;
    let still3 = 0.6 * (ph * 0.6 + 1.0).sin() + 0.4 * (ph * 2.1).sin();
    let live2 = 0.6 * (t * 0.71 + ph).sin() + 0.4 * (t * 1.13 + ph * 1.7).sin() + 0.35;
    let live3 = 0.6 * (t * 0.93 + ph * 0.6 + 1.0).sin() + 0.4 * (t * 1.57 + ph * 2.1).sin();
    let a2 = total * k * (0.05 + 0.04 * seek) * (still2 + (live2 - still2) * seek);
    let a3 = total * k * ((0.03 + 0.02 * seek) * (still3 + (live3 - still3) * seek) + 0.04 * seek * (t * 3.1 + ph * 1.3).sin());
    let base = path.to_vec();
    use std::f32::consts::PI;
    for i in 1..n - 1 {
        let q = acc[i] / total;
        let pin = ((1.0 - q) / 0.18).clamp(0.0, 1.0);
        let pin = pin * pin * (3.0 - 2.0 * pin);
        let off = ks * (a2 * (2.0 * PI * q).sin() + a3 * (3.0 * PI * q).sin()) * pin;
        let (dx, dy) = (base[i + 1].0 - base[i - 1].0, base[i + 1].1 - base[i - 1].1);
        let l = dx.hypot(dy).max(1e-4);
        path[i] = (base[i].0 - dy / l * off, base[i].1 + dx / l * off);
    }
}

/// Its delivery (Benjamin, 17 Dec): falling, the heat shield round its lower
/// body and folded legs, blunt at its foot, glowing from the foot up as it
/// comes in faster (incandescent where it meets the air; dimmer on airless
/// bodies, where only the lever's spectacle heats it), a sheath of fire under
/// it and streaks of fire and smoke trailing up off its edges; on the hit, a
/// flash, and the shield bursting into glowing plates thrown out and up,
/// cooling as they fly. Returns the blocks drawn.
#[allow(clippy::too_many_arguments)]
fn draw_delivery(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, p: &Pose, a: &dft_sim::swarm::AccView, now: f64, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, lights: &mut Vec<(f64, f64, f64, [f32; 3], f32)>, puffs: &mut Puffs, ground: Option<&dyn Fn((f64, f64)) -> (f64, f64)>) -> usize {
    let t = p.boot.t;
    if t > 300.0 {
        return 0;
    }
    let pp = machines::params();
    let (bot, rad, top) = (ap(&pp, "shield_bottom") as f32, ap(&pp, "shield_r") as f32, ap(&pp, "shield_top") as f32);
    let (ca, sa) = (p.angle.cos(), p.angle.sin());
    let up = (-sa, ca);
    let world = |x: f32, y: f32| (p.mid.0 + x as f64 * ca - y as f64 * sa, p.mid.1 + x as f64 * sa + y as f64 * ca);
    // The shield's half-width at height y (from the collar's underside): a
    // blunt dome at its foot, tapering up to the collar.
    let half = |y: f32| -> f32 {
        let knee = -bot + 40.0;
        if y < knee {
            rad * (1.0 - ((knee - y) / 40.0).powi(2)).max(0.0).sqrt()
        } else {
            rad - (rad - 34.0) * ((y - knee) / (top - knee)).clamp(0.0, 1.0)
        }
    };
    let mut quads = 0;
    // (How hot: faster as it falls; in air hotter.)
    // (Coming in hot: Benjamin, 17 Dec. Its own engines' braking burn heats
    // it on airless bodies too.)
    // (Heat needs air (the accuracy critic, 17 Dec): in it, white hot; over
    // it, only what the lever's `acc_entry` gives, today's as Benjamin asked.)
    let h_air = (p.mid.0.hypot(p.mid.1) - (a.foot_r.iter().sum::<f64>() / 4.0) - bot as f64).max(0.0);
    let in_air = a.air_m > 50.0 && h_air < a.air_m;
    if t < 0.0 {
        let pre = crate::acc_devices::entry_lever()[0];
        let heat = if in_air { 1.25 } else { (p.boot.fall as f64).powf(1.5) * 0.9 * pre };
        let mut ras = Raster::new(scr, to_screen(p.mid.0, p.mid.1), p.angle as f32);
        let mut y = -bot;
        while y <= top {
            let w = half(y);
            let n = w.ceil() as i32;
            for x in -n..=n {
                let g = unit(((x + 400) as u64) << 12 ^ (y as i64 + 400) as u64, 0x5E1D) as f32;
                let seam = (y as i32).rem_euclid(7) == 0 || ((x + (y as i32 / 7) * 3).rem_euclid(11) == 0);
                // (Hottest at its foot, where it meets the air.)
                let from_foot = ((y + bot) / (top + bot)).clamp(0.0, 1.0) as f64;
                let h = heat * (1.0 - from_foot).powf(1.3) * (0.85 + 0.15 * g as f64);
                let c = if h > 0.12 {
                    FIRE.at((1.0 - h).clamp(0.0, 1.0) * 0.75 + if seam { 0.12 } else { 0.0 })
                } else if seam {
                    Metal::Dark.rgb(0.2)
                } else {
                    Metal::Armour.lit(g * 0.4, -1)
                };
                ras.put(x as f32, y, lin(c));
            }
            y += 1.0;
        }
        // The sheath of fire under it, flickering.
        if heat > 0.15 {
            for x in -(rad as i32 + 4)..=(rad as i32 + 4) {
                let u = x as f32 / (rad + 4.0);
                // (A cap hugging its foot, 3-6 blocks, its edge churning
                // slowly; no flicker: the art critic, 17 Dec.)
                let churn = ((now as f32 * 1.3 + x as f32 * 0.21).sin() + (now as f32 * 0.7 - x as f32 * 0.13).sin()) * 0.75;
                let thick = (3.0 + 3.0 * heat.min(1.0) as f32 * (1.0 - u * u) + churn).max(1.0) as i32;
                let foot_y = -bot + 6.0 * u * u * u.abs().sqrt();
                for k in 1..=thick {
                    let q = k as f64 / thick as f64;
                    ras.put(x as f32, (foot_y - k as f32).round(), lin(FIRE.at((0.12 + 0.35 * q + 0.3 * (1.0 - heat.min(1.0))).min(0.6))));
                }
            }
        }
        quads += ras.flush(pos, col);
        // Streaks of fire trailing up off its edges, and smoke in air.
        if heat > 0.1 {
            let mut ras = Raster::new(scr, to_screen(p.mid.0, p.mid.1), p.angle as f32);
            for i in 0..18u64 {
                let side = if i % 2 == 0 { -1.0f32 } else { 1.0 };
                let y0 = -bot + 6.0 + 30.0 * unit(i, 0x5E1F) as f32;
                let x0 = side * (half(y0) + 1.0);
                let len = (40.0 + 260.0 * heat.min(1.25) as f32) * (0.5 + 0.5 * unit(i, 0x5E20) as f32) * (0.9 + 0.1 * (now as f32 * 2.0 + i as f32).sin());
                for k in 0..len as i32 {
                    let q = k as f32 / len;
                    let wob = (q * 9.0 + now as f32 * 7.0 + i as f32).sin() * 2.0 * q;
                    let c = if q < 0.3 { FIRE.at(0.15 + q as f64) } else if q < 0.7 { FIRE.at(0.45 + q as f64 * 0.4) } else { FIRE.0[6] };
                    ras.put((x0 + side * q * 10.0 + wob).round(), (y0 + k as f32).round(), lin(c));
                }
            }
            quads += ras.flush(pos, col);
            if in_air {
                for s in [-1.0f32, 1.0] {
                    let (wx, wy) = world(s * rad, -bot + 20.0);
                    puffs.smoke.push((wx, wy, 0.0, (0.6 * heat) as f32, 0.6, false));
                }
                // Its wake in the fluid (the director, 17 Dec: "a
                // world-space fluid flame along the path"; the accuracy
                // critic: the shock layer is hot air at drag power, its
                // ablator's char the fuel): hot gas off its foot, left
                // behind where it passed, the char burning in it.
                // (Along the way it came this frame, so the wake is one
                // trail, not a bead a frame.)
                // (Shed from its shoulders in turn, thrown aside, each its
                // own size, so it is two uneven ropes and not a pipe (the
                // cinematic and art critics, 17 Dec); its char's soot dark.
                // Poured by game time (`per_s` a game second, each frame's
                // stretch of the way), so the same at any frame rate.)
                let per_s = 60.0f64;
                let step = (a.impact_mps / per_s) as f32;
                let along = (ca as f32, sa as f32);
                for k in 0..4u64 {
                    let side = if (k + (now * per_s) as u64) % 2 == 0 { -1.0f32 } else { 1.0 };
                    let u = unit((now * 240.0) as u64 + k, 0x3A7E) as f32;
                    // (From just over its top, where it has been: poured from its foot,
                    // drawn over the machines the fire hid the package itself.)
                    let (wx, wy) = world(side * rad * 0.2, top + 25.0 + step * k as f32 / 4.0);
                    let sv = side * (10.0 + 25.0 * u);
                    puffs.fire.push(FirePuff { at: (wx, wy), r: rad as f64 * (0.18 + 0.22 * u as f64), fuel: 0.006, burn: 2.5, heat: 1900.0, vel: (along.0 * sv, along.1 * sv), dust: 0.0, soot: 0.003, room: if k == 0 { 250.0 } else { 0.0 }, per_s, keep: 6.0 });
                }
            }
        }
        let foot = world(0.0, -bot);
        lights.push((foot.0, foot.1, 60.0, light_c(FIRE.at(0.2)), (0.4 + 2.0 * heat) as f32));
        return quads;
    }
    // The hit: a flash; the shield bursting into plates thrown out and up,
    // glowing, cooling, falling at the body's pull, gone by 8 s.
    let foot = world(0.0, -bot);
    if t < 0.6 {
        lights.push((foot.0, foot.1, 160.0, light_c(FIRE.at(0.05)), (5.0 * (1.0 - t / 0.6)) as f32));
    }
    if t < 0.3 {
        for k in [-40.0f64, 0.0, 40.0] {
            puffs.dust.push((foot.0 + up.1 * k, foot.1 - up.0 * k, 40.0));
        }
    }
    // The impact's fireball, formed in its first frame: shock-heated air
    // (at 2 km/s the strike melts and vaporises no rock: about 1 GPa, and
    // the air behind its shock is about 2,280 K: the accuracy critic, 17
    // Dec), dusty, not burning (no fuel: drawn as plates), already moving
    // out and up, its lobes uneven; about a fifth of the strike's energy
    // (some 3e11 J: about 1e6 m³ at 2,000 K over the air). Then a low,
    // cold surge of dust running out along the ground (side to side:
    // Benjamin, 17 Dec). Its light lasts as it burns down. Only in air.
    if t < 2.5 && in_air {
        let hot = foot;
        let hi = (hot.0 + up.0 * 80.0, hot.1 + up.1 * 80.0);
        let g = ground.map(|f| f(hi)).unwrap_or(hot);
        let k = 1.0 - t / 2.5;
        lights.push((g.0 + up.0 * 25.0, g.1 + up.1 * 25.0, 130.0, light_c(FIRE.at(0.3)), (2.5 * k * k) as f32));
    }
    if t < 1.2 && in_air {
        let pit = 100.0f64;
        let g = {
            let hi = (foot.0 + up.0 * 80.0, foot.1 + up.1 * 80.0);
            ground.map(|f| f(hi)).unwrap_or(foot)
        };
        for s in [-1.0f64, 1.0] {
            let u = unit(a.id as u64 * 7 + (s > 0.0) as u64, 0x5A2C);
            let sp = 55.0 + 40.0 * u;
            let at = (g.0 + up.0 * 6.0 + up.1 * s * 0.6 * pit, g.1 + up.1 * 6.0 - up.0 * s * 0.6 * pit);
            puffs.fire.push(FirePuff { at, r: 22.0, fuel: 0.0, burn: 0.0, heat: 60.0, vel: ((up.1 * s * sp + up.0 * 3.0) as f32, (-up.0 * s * sp + up.1 * 3.0) as f32), dust: 0.03, soot: 0.0, room: 4.0 * pit, per_s: 6.0, keep: 25.0 });
        }
    }
    // (Poured all through its first 0.4 s, its growth: the grid spreads
    // a hot pour thin by its own expansion within a step or two, where the
    // real gas keeps its heat as it swells.)
    if t < 0.4 && in_air {
        // (About the package's own width: it hides it.)
        let pit = 100.0f64;
        // (From the ground's top over its foot: the foot is in the ground by
        // then, and what was poured from it went into rock, and was lost.)
        let foot = {
            let hi = (foot.0 + up.0 * 80.0, foot.1 + up.1 * 80.0);
            ground.map(|f| f(hi)).unwrap_or(foot)
        };
        // (Low, round its foot, rolling out along the ground: poured over
        // the body it rose off its top as a white band, the package seen
        // all through: 17 Dec, filmed.)
        for (k, (ox, oy)) in [(0.0f64, 0.12f64), (-0.55, 0.08), (0.55, 0.08), (-0.3, 0.3), (0.3, 0.3)].into_iter().enumerate() {
            let at = (foot.0 + up.0 * oy * pit + up.1 * ox * pit, foot.1 + up.1 * oy * pit - up.0 * ox * pit);
            let out = (up.0 * 8.0 + up.1 * ox * 90.0, up.1 * 8.0 - up.0 * ox * 90.0);
            let u = unit(a.id as u64 * 13 + k as u64, 0x5A2B);
            puffs.fire.push(FirePuff { at, r: pit * (0.22 + 0.16 * u), fuel: 0.0, burn: 0.0, heat: (1500.0 + 500.0 * u) as f32, vel: (out.0 as f32, out.1 as f32), dust: 0.012, soot: 0.0006, room: 3.0 * pit, per_s: 30.0, keep: 25.0 });
        }
    }
    // The shield's plates: 16 slabs of 4-8 m peeled off its real shape,
    // thrown out and up slower than the body's escape (they land), tumbling,
    // cooling FIRE 3 to 5 then soot, lying where they land as scorched
    // wreckage (the art critic, 17 Dec: "the shield is the explosion"). Each
    // its own small raster, off screen skipped (the performance critic: one
    // raster over all of them grew with their spread).
    let g = a.g.max(0.01);
    let mut mem = PLATES.lock().unwrap();
    let ps = mem.entry(a.id).or_insert_with(Vec::new);
    if ps.is_empty() || (ps[0].born - a.landed).abs() > 1e-6 {
        ps.clear();
        for i in 0..16u64 {
            let y0 = -bot + (top + bot) * (0.1 + 0.8 * unit(i, 0x5E21) as f32);
            let side = if i % 2 == 0 { -1.0f32 } else { 1.0 };
            let x0 = side * half(y0) * 0.92;
            let o = world(x0, y0);
            let (ox, oy) = ((o.0 - p.mid.0) as f64, (o.1 - p.mid.1) as f64);
            let ol = ox.hypot(oy).max(1.0);
            let sp = 8.0 + 17.0 * unit(i, 0x5E23);
            ps.push(Plate { at: o, vel: (ox / ol * sp + up.0 * 6.0, oy / ol * sp + up.1 * 6.0), spin: (unit(i, 0x5E26) - 0.5) * 3.0, ang: 0.0, size: (4.0 + 4.0 * unit(i, 0x5E24)) as f32, landed: None, born: a.landed, last: a.landed });
        }
    }
    for (i, pl) in ps.iter_mut().enumerate() {
        // (Flown on to now in steps, landing where it meets the ground.)
        let mut tt = pl.last;
        while pl.landed.is_none() && tt < now {
            let dt = (now - tt).min(0.05);
            let r = pl.at.0.hypot(pl.at.1).max(1.0);
            pl.vel = (pl.vel.0 - pl.at.0 / r * g * dt, pl.vel.1 - pl.at.1 / r * g * dt);
            pl.at = (pl.at.0 + pl.vel.0 * dt, pl.at.1 + pl.vel.1 * dt);
            pl.ang += pl.spin * dt;
            tt += dt;
            let gr = ground.map(|f| f(pl.at)).unwrap_or_else(|| { let r = pl.at.0.hypot(pl.at.1); (pl.at.0 / r * (r - 1.0), pl.at.1 / r * (r - 1.0)) });
            if pl.at.0.hypot(pl.at.1) <= gr.0.hypot(gr.1) + 0.5 && tt - pl.born > 0.3 {
                pl.at = gr;
                pl.landed = Some(tt);
            }
        }
        pl.last = now.max(pl.last);
        let sp = to_screen(pl.at.0, pl.at.1);
        if sp.x.abs() > 4000.0 || sp.y.abs() > 4000.0 {
            continue;
        }
        let age = (now - pl.born).max(0.0);
        let ang = if pl.landed.is_some() { (pl.at.1.atan2(pl.at.0) - std::f64::consts::FRAC_PI_2) as f32 } else { pl.ang as f32 };
        let mut ras = Raster::new(scr, sp, ang);
        let (w, hgt) = (pl.size.ceil() as i32, (pl.size * 0.4).ceil().max(1.0) as i32);
        for u in -w / 2..=w / 2 {
            for v in 0..hgt {
                let d = unit(((u + 64) as u64) << 8 ^ (v as u64) ^ (i as u64) << 20, 0x5E27);
                // (Cooling: hot white-orange to FIRE 5 over 6 s, soot by 20.)
                let c = if age < 6.0 { FIRE.at((0.25 + age / 6.0 * 0.45 + d * 0.08).min(0.72)) } else if age < 20.0 { if d < (age - 6.0) / 14.0 { FIRE.0[6] } else { FIRE.0[5] } } else { FIRE.0[6] };
                ras.put(u as f32, v as f32, lin(c));
            }
        }
        quads += ras.flush(pos, col);
    }
    quads
}

/// The shield's plates in flight and lying where they landed, by
/// Accumulator (see `draw_delivery`).
struct Plate {
    at: (f64, f64),
    vel: (f64, f64),
    spin: f64,
    ang: f64,
    size: f32,
    landed: Option<f64>,
    born: f64,
    last: f64,
}

static PLATES: std::sync::LazyLock<std::sync::Mutex<HashMap<u32, Vec<Plate>>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

/// A light's colour (0-255) from a palette step.
fn light_c(c: [f32; 3]) -> [f32; 3] {
    [c[0] * 255.0, c[1] * 255.0, c[2] * 255.0]
}

/// The charge shown, eased toward the simulation's over about 2 s (a cell
/// leaving never drops the glow in one frame: the art critic).
/// Its fire's level shown (0 to 1): up over about a second when it lights, banked down over 3 s
/// when it goes out (the cinematic critic, round 2: "goes out like a light switch"; an end is a
/// sequence, not a switch, 26 Nov).
/// (The drawn state holds at least 10 s on or off before it changes, so a hopper that runs dry
/// and refills doesn't flicker: the director, round 2. How it is drawn only; the sim's `burning`
/// is unchanged.) Returns the level and the seconds since it was last drawn going out.
pub fn eased_heat(id: u32, on: bool, t: f64) -> (f64, f64, f64) {
    // (level, last t, drawn on, when the drawn state last changed)
    static SHOWN: std::sync::LazyLock<std::sync::Mutex<HashMap<u32, (f64, f64, bool, f64)>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    let mut m = SHOWN.lock().unwrap();
    let e = m.entry(id).or_insert((if on { 1.0 } else { 0.0 }, t, on, t - 1e3));
    if on != e.2 && t - e.3 >= 10.0 {
        e.2 = on;
        e.3 = t;
    }
    let dt = (t - e.1).clamp(0.0, 1.0);
    // (Relighting over 2 s with one stall; going out over 3 s.)
    let stall = e.2 && (0.8..1.2).contains(&(t - e.3));
    e.0 = if e.2 { if stall { e.0 } else { (e.0 + dt / 1.6).min(1.0) } } else { (e.0 - dt / 3.0).max(0.0) };
    e.1 = t;
    (e.0, if e.2 { -1.0 } else { t - e.3 }, if e.2 { t - e.3 } else { -1.0 })
}

/// A drawn cell's size in whole metres at `mpp` (as `Raster` folds them).
fn grid_cells_m(mpp: f64) -> i32 {
    mpp.ceil().max(1.0) as i32
}

/// The model's cells to draw at a drawn cell of `g` metres: all of them at 1; zoomed out, the
/// last of each g x g (a live one first, so lamps and eyes stay), by the model's identity.
fn thinned(pic: &Pic, key: (usize, usize, u64), g: i32) -> std::sync::Arc<Vec<usize>> {
    type Key = ((usize, usize, u64), i32);
    static THIN: std::sync::LazyLock<std::sync::Mutex<HashMap<Key, std::sync::Arc<Vec<usize>>>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    if let Some(v) = THIN.lock().unwrap().get(&(key, g)) {
        return v.clone();
    }
    let v: Vec<usize> = if g <= 1 {
        (0..pic.cells.len()).collect()
    } else {
        let mut best: HashMap<(i32, i32), (usize, bool)> = HashMap::new();
        for (i, c) in pic.cells.iter().enumerate() {
            let k = (c.0.div_euclid(g), c.1.div_euclid(g));
            let live = matches!(c.2, B::Lamp | B::Eye | B::Vent);
            let e = best.entry(k).or_insert((i, live));
            if live || !e.1 {
                *e = (i, live);
            }
        }
        let mut v: Vec<usize> = best.into_values().map(|x| x.0).collect();
        v.sort_unstable();
        v
    };
    let v = std::sync::Arc::new(v);
    let mut m = THIN.lock().unwrap();
    if m.len() > 256 {
        m.clear();
    }
    m.insert((key, g), v.clone());
    v
}

/// The ground's colour under an Accumulator (sRGB 0-1), times `k`.
pub fn ground_c(a: &dft_sim::swarm::AccView, k: f32) -> [f32; 3] {
    let g = a.ground_rgb;
    [(g[0] as f32 / 255.0 * k).min(1.0), (g[1] as f32 / 255.0 * k).min(1.0), (g[2] as f32 / 255.0 * k).min(1.0)]
}

/// The black hole's rotor's angle, turned on at `w` rad/s (its jets' pace) since the last frame,
/// kept by its id: it speeds up and slows without a jump.
fn rotor_angle(id: u32, t: f64, w: f64) -> f64 {
    static ANG: std::sync::LazyLock<std::sync::Mutex<HashMap<u32, (f64, f64)>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    let mut m = ANG.lock().unwrap();
    let e = m.entry(id).or_insert((0.0, t));
    let dt = (t - e.1).clamp(0.0, 0.5);
    e.0 = (e.0 + w * dt).rem_euclid(std::f64::consts::TAU * 1000.0);
    e.1 = t;
    e.0
}

/// The hull's baked still blocks for a model's cells (by their address), device and finish.
/// (The model by its cells' address and count and the numbers' generation: a model rebuilt after
/// a change of numbers never takes an old one's bake.)
fn baked_hull(cells: (usize, usize, u64), tier: u8, finish: [f32; 3], make: impl FnOnce() -> Vec<Option<[f32; 4]>>) -> std::sync::Arc<Vec<Option<[f32; 4]>>> {
    type Key = ((usize, usize, u64), u8, [u32; 3]);
    static BAKED: std::sync::LazyLock<std::sync::Mutex<HashMap<Key, std::sync::Arc<Vec<Option<[f32; 4]>>>>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    let key = (cells, tier, finish.map(f32::to_bits));
    if let Some(v) = BAKED.lock().unwrap().get(&key) {
        return v.clone();
    }
    let v = std::sync::Arc::new(make());
    let mut m = BAKED.lock().unwrap();
    // (Models are rebuilt when the data changes: never more than a few dozen kept.)
    if m.len() > 64 {
        m.clear();
    }
    m.insert(key, v.clone());
    v
}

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
#[derive(Default)]
pub struct Puffs {
    pub smoke: Vec<(f64, f64, f64, f32, f32, bool)>,
    pub dust: Vec<(f64, f64, f32)>,
    /// Fire for the fluid (docs/design/fluid-fire.md), poured by the game.
    pub fire: Vec<FirePuff>,
}

/// Fire put into the fluid: where, how wide (m), its fuel (kg/m³), how fast
/// it burns (1/s, its turnover), how hot it comes in (K over the air), its
/// velocity (m/s), its dust and soot (kg/m³: what glows), and the room it
/// asks for (m).
#[derive(Clone, Copy, Debug)]
pub struct FirePuff {
    pub at: (f64, f64),
    pub r: f64,
    pub fuel: f32,
    pub burn: f32,
    pub heat: f32,
    pub vel: (f32, f32),
    pub dust: f32,
    pub soot: f32,
    pub room: f64,
    /// At most this many a second (a fireball's once).
    pub per_s: f64,
    /// How long its room is kept after it was last asked for (s).
    pub keep: f64,
}

/// The tier's light colour (0-255) and palette step for its glow.
pub fn tier_glow(tier: u8, q: f64) -> [f32; 3] {
    match tier {
        0 => FIRE.at(q),
        1 => crate::acc_devices::CRIT.at(q),
        2 => crate::acc_devices::HALO.at(q),
        3 => PLASMA.at(q * 0.8),
        _ => FIRE.at(q * 0.6),
    }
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
        let (v1, r1) = acc_vox(dseed, 0, &p.with(&[("accumulator.lobe_w_min", 44.0), ("accumulator.lobe_w_max", 44.0), ("accumulator.heart_r", 24.0)]));
        assert!(span(&v1, |c| c.0) > span(&v0, |c| c.0) + 10, "the lobes' width");
        assert!(span(&r1, |c| c.0) > span(&r0, |c| c.0), "the heart's size");
        // (Taller than it is wide, the body: Benjamin, 16 Dec.)
        assert!(span(&v0, |c| c.1) > span(&v0, |c| c.0), "the body {} tall, {} wide", span(&v0, |c| c.1), span(&v0, |c| c.0));
        let tall = p.with(&[("accumulator.lobe_h_min", 130.0), ("accumulator.lobe_h_max", 130.0)]);
        let (v2, _) = acc_vox(dseed, 0, &tall);
        let maw_top = |v: &Vox| v.hold.iter().map(|c| c.1).max().unwrap();
        assert!(maw_top(&v2) > maw_top(&v0) + 15, "the maw rises with the lobes: {} and {}", maw_top(&v0), maw_top(&v2));
        assert_eq!(acc_hips(&p.with(&[("accumulator.hip_ring", 30.0)]))[3], 16);
    }

    #[test]
    fn the_heart_hangs_well_off_the_ground() {
        // (Benjamin, 16 Dec: "reactor hanging below and well off the ground";
        // the director: at least 38 m of air under it at its deepest drop.)
        let p = machines::params();
        for tier in 0..5u8 {
            let h = heart_vox(tier, &p);
            let low = h.cells.keys().map(|c| c.1).min().unwrap();
            let depth = (h.anchor.1 - low) as f64;
            let clear = ap(&p, "ride") - ap(&p, "heart_hang") - depth - ap(&p, "drop");
            assert!(clear >= 38.0, "tier {tier}: {clear:.0} m under the heart");
        }
    }
}

/// Whether the vents are to be grouped into stack tops (no stacks known).
fn tops_empty_ok(stacks: &[(i32, i32)]) -> bool {
    stacks.is_empty()
}
