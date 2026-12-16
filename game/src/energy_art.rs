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
pub const PLASMA: Steps = Steps(&[[1.0, 1.0, 1.0], [0.9, 0.86, 1.0], [0.74, 0.64, 1.0], [0.52, 0.38, 0.92], [0.38, 0.24, 0.66], [0.27, 0.19, 0.42], [0.3, 0.27, 0.36]]);

fn unit(a: u64, b: u64) -> f64 {
    dft_sim::noise::unit(dft_sim::noise::hash(a, b as i64, 0, 0xEA27))
}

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
    ap(&p, "ride") + ap(&p, "hull_h_max") + ap(&p, "needle_h_max").max(ap(&p, "chimney_h_max")).max(ap(&p, "tower_h")) + 20.0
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
    let mut v = Vox::default();
    let l = api(p, "length").max(60);
    let zf = api(p, "depth").max(12) - 1;
    let ch_h = rng(90, "hull_h").max(8);
    let chamfer = api(p, "chamfer").max(0);
    let a = |m: Metal| B::M(m);
    // The hull: a long armoured block, its ends chamfered, its belly drawn in.
    for x in 0..l {
        let end = x.min(l - 1 - x);
        let cut = (chamfer - end).max(0);
        let top = ch_h - cut / 2;
        let bot = cut / 2;
        for y in bot..=top {
            let inset = if y < 3 { 3 - y } else { 0 } + cut / 3;
            v.fill(x, x, y, y, inset, zf - inset, a(Metal::Armour));
        }
    }
    // A light rim along its top edge, dark plate seams on its face.
    for x in 4..l - 4 {
        v.put(x, ch_h, zf, a(Metal::Light));
    }
    let (se0, se1) = (api(p, "seam_every_min").max(2), api(p, "seam_every_max").max(2));
    let mut x = ri(1, 10, 18);
    while x < l - 6 {
        for y in 2..ch_h {
            v.put(x, y, zf, a(Metal::Dark));
        }
        x += ri(x as u64 + 2, se0, se1);
    }
    for &y in &[ch_h * 9 / 26, ch_h * 18 / 26] {
        for x in 4..l - 4 {
            if v.has(x, y, zf) {
                v.put(x, y, zf, a(Metal::Dark));
            }
        }
    }
    // Grilles: rows of dark vents low on the face.
    for k in 0..rng(3, "grilles") {
        let gx = ri(10 + k as u64, 12, (l - 30).max(13));
        for x in gx..gx + 8 {
            for y in (3..8).step_by(2) {
                v.put(x, y, zf, a(Metal::Dark));
            }
        }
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
    // Sinew cable bundles along its face, sagging between brackets.
    let (cs0, cs1) = (api(p, "cable_span_min").max(4), api(p, "cable_span_max").max(4));
    let sag_m = ap(p, "cable_sag") as f32;
    for (ci, &cy) in [ch_h * 5 / 26, ch_h * 14 / 26].iter().enumerate() {
        let mut bx = 6;
        while bx < l - 20 {
            let span = ri(bx as u64 * 3 + ci as u64, cs0, cs1);
            for i in 0..=span {
                let u = i as f32 / span as f32;
                let sag = (sag_m * (std::f32::consts::PI * u).sin()) as i32;
                v.put(bx + i, cy - sag, zf + 1, a(Metal::Sinew));
            }
            v.fill(bx, bx + 1, cy - 1, cy + 1, zf + 1, zf + 1, a(Metal::Armour));
            bx += span;
        }
    }
    // Hip housings, near and far: a heavy block with a dark socket.
    let (hw, hh) = (api(p, "hip_w").max(2), api(p, "hip_h").max(4));
    for hx in acc_hips(p) {
        for (z0, z1, near) in [(zf + 1, zf + 3, true), (-3, -1, false)] {
            v.fill(hx - hw, hx + hw, 1, hh, z0, z1, a(Metal::Armour));
            let zc = if near { z1 } else { z0 };
            v.fill(hx - 2, hx + 2, hh / 2 - 2, hh / 2 + 2, zc, zc, a(Metal::Dark));
            v.sockets.push((hx, hh / 2 + 1, zc, near));
        }
    }
    // The sensor cab at the front: lower, forward, a cluster of eyes.
    let cab_len = api(p, "cab_len").max(4);
    let cab_h = api(p, "cab_h").max(8);
    let cab_x = l - cab_len;
    for x in cab_x..l + 7 {
        let hh = cab_h - ((x - cab_x) as f32 * 0.25) as i32;
        v.fill(x, x, 4, hh, 8, zf - 6, a(Metal::Armour));
    }
    let ey = cab_h - 5;
    for &(ex, ey) in &[(l - 2, ey), (l + 1, ey + 1), (l + 4, ey), (l - 1, ey - 3), (l + 2, ey - 3), (l + 5, ey - 2)] {
        v.put(ex, ey, zf - 5, B::Eye);
        v.put(ex + 1, ey, zf - 5, B::Eye);
        v.put(l + 7, ey, 12 + (ex - l).rem_euclid(14), B::Eye);
    }
    for x in cab_x..l + 6 {
        v.put(x, cab_h - 1, zf - 5, a(Metal::Light));
    }
    // The deck.
    let deck = ch_h + 1;
    v.fill(6, l - 16, deck, deck, 2, zf - 2, a(Metal::Dark));
    // The receiving bay, forward: walls round a hold where fuel comes in.
    let rb1 = l - rng(21, "recv_end");
    let rb0 = rb1 - rng(20, "recv_w").max(4);
    let rh = rng(22, "recv_h").max(3);
    for x in rb0..=rb1 {
        for y in deck + 1..=deck + rh {
            let wall = x == rb0 || x == rb1 || y == deck + rh;
            v.put(x, y, zf - 1, if wall { a(Metal::Armour) } else { B::Hold });
            v.put(x, y, 2, a(Metal::Armour));
        }
    }
    let mut hold = Vec::new();
    for y in deck + 1..deck + rh {
        for x in rb0 + 1..rb1 {
            hold.push((x, y, zf - 1));
        }
    }
    v.hold = hold;
    for &cx in &[rb0, rb1] {
        v.put(cx, deck + rh + 1, zf - 1, B::Lamp);
    }
    // The export bay, aft: a frame of racks, glowing cells in rows.
    let eb0 = rng(23, "export_start");
    let eb1 = eb0 + rng(24, "export_w").max(4);
    let eh = rng(25, "export_h").max(4);
    for x in eb0..=eb1 {
        for y in deck + 1..=deck + eh {
            let frame = x == eb0 || x == eb1 || y == deck + eh || y == deck + 1;
            let slot = !frame && (x - eb0) % 3 != 0 && (y - deck) % 4 != 0;
            v.put(x, y, zf - 2, if frame { a(Metal::Armour) } else if slot { B::Lamp } else { a(Metal::Dark) });
            v.put(x, y, 3, a(Metal::Armour));
        }
    }
    // Crane arms: segmented, a joint every few blocks, a sinew cable along.
    let seg_len = ap(p, "crane_seg").max(2.0) as f32;
    for (k, base) in [(0u64, rb0 - 4), (1u64, eb1 + 4)] {
        let mut pt = (base as f32, deck as f32);
        let dir = if k == 0 { 1.0f32 } else { -1.0 };
        let segs = rng(30 + k, "crane_segs");
        for s in 0..segs {
            let ang = (70.0 - 35.0 * s as f32).to_radians();
            for i in 0..seg_len as i32 {
                let (x, y) = (pt.0 + dir * ang.cos() * i as f32, pt.1 + ang.sin() * i as f32);
                v.fill(x as i32, x as i32 + 1, y as i32, y as i32 + 1, zf - 5, zf - 4, a(Metal::Armour));
                v.put(x as i32, y as i32 + 2, zf - 3, a(Metal::Sinew));
            }
            pt = (pt.0 + dir * ang.cos() * seg_len, pt.1 + ang.sin() * seg_len);
            v.fill(pt.0 as i32 - 1, pt.0 as i32 + 1, pt.1 as i32 - 1, pt.1 as i32 + 1, zf - 6, zf - 3, a(Metal::Bone));
        }
    }
    // A mast at the front, segmented.
    let mx = l - 22;
    for y in deck..deck + rng(31, "mast") {
        v.fill(mx, mx + 1, y, y, zf - 8, zf - 7, a(if (y / 3) % 2 == 0 { Metal::Armour } else { Metal::Dark }));
    }
    // The stacks, by the device it runs (mid-deck): furnace chimneys; fission
    // cooling towers; fusion spires of stacked pods; antimatter needles in
    // collars; one squat dark crown for the black hole. A vent block marks
    // each mouth and glow band (drawn by tier each frame).
    let (s0, s1) = (eb1 + 8, rb0 - 8);
    let zc = zf / 2;
    match tier {
        0 => {
            let n = rng(40, "chimneys").max(1);
            for i in 0..n {
                let cx = s0 + (s1 - s0) * (2 * i + 1) / (2 * n);
                let tall = rng(41 + i as u64, "chimney_h").max(4);
                let wdt = rng(45 + i as u64, "chimney_w").max(1);
                for y in deck..deck + tall {
                    let band = (y - deck) % 8 == 7;
                    v.fill(cx - wdt, cx + wdt, y, y, zc - wdt, zc + wdt + 4, a(if band { Metal::Dark } else { Metal::Armour }));
                }
                v.fill(cx - wdt + 1, cx + wdt - 1, deck + tall, deck + tall, zc - wdt + 1, zc + wdt + 3, B::Vent);
            }
        }
        1 => {
            let n = api(p, "towers").max(1);
            let tall = api(p, "tower_h").max(4);
            let r0 = ap(p, "tower_r").max(2.0) as f32;
            let waist = ap(p, "tower_waist") as f32;
            for i in 0..n {
                let cx = s0 + (s1 - s0) * (2 * i + 1) / (2 * n);
                for y in 0..tall {
                    let t = y as f32 / tall as f32;
                    let rr = (r0 * (1.0 - waist * (std::f32::consts::PI * t).sin())) as i32;
                    for dx in -rr..=rr {
                        let dz = ((rr * rr - dx * dx) as f32).sqrt() as i32;
                        v.put(cx + dx, deck + y, zc + dz, a(if y % 6 == 5 { Metal::Dark } else { Metal::Armour }));
                    }
                }
                let mouth = (r0 * 0.82) as i32;
                for dx in -mouth..=mouth {
                    v.put(cx + dx, deck + tall, zc + 6, B::Vent);
                }
            }
        }
        2 => {
            let n = api(p, "spires").max(1);
            for i in 0..n {
                let cx = s0 + (s1 - s0) * (2 * i + 1) / (2 * n);
                let pods = rng(50 + i as u64, "pods").max(1);
                for q in 0..pods {
                    let y0 = deck + q * 6;
                    v.fill(cx - 3, cx + 3, y0, y0 + 4, zc - 3, zc + 3, a(Metal::Armour));
                    v.fill(cx - 2, cx + 2, y0 + 5, y0 + 5, zc - 2, zc + 3, B::Vent);
                }
            }
        }
        3 => {
            let n = api(p, "needles").max(1);
            for i in 0..n {
                let cx = s0 + (s1 - s0) * (2 * i + 1) / (2 * n);
                let tall = rng(60 + i as u64, "needle_h").max(4);
                for y in deck..deck + tall {
                    let collar = (y - deck) % 10 == 0;
                    let rr = if collar { 4 } else { 1 };
                    v.fill(cx - rr, cx + rr, y, y, zc - rr, zc + rr, a(if collar { Metal::Bone } else { Metal::Armour }));
                    if collar {
                        v.put(cx, y + 1, zc + 2, B::Vent);
                    }
                }
                v.put(cx, deck + tall, zc + 1, B::Vent);
            }
        }
        _ => {
            let cx = (s0 + s1) / 2;
            let tall = api(p, "crown_h").max(4);
            let r0 = api(p, "crown_r").max(3);
            for y in 0..tall {
                let rr = (r0 - y * r0 / (tall + tall / 2).max(1)).max(2);
                v.fill(cx - rr, cx + rr, deck + y, deck + y, zc - rr, zc + rr, a(if y % 5 == 4 { Metal::Bone } else { Metal::Dark }));
            }
            v.fill(cx - r0 / 2, cx + r0 / 2, deck + tall, deck + tall + 1, zc, zc + 6, B::Vent);
        }
    }
    v.anchor = (l / 2, 0);
    hollow(&mut v);
    // The reactor: a pod slung under it, ribbed, its seams glowing with the
    // device inside (the heart).
    let mut rv = Vox::default();
    let (rx, ry, rz) = (ap(p, "reactor_rx").max(4.0) as f32, ap(p, "reactor_ry").max(4.0) as f32, ap(p, "reactor_rz").max(4.0) as f32);
    let rib_every = api(p, "reactor_rib_every").max(2);
    let s4 = (ry * 4.0 / 17.0).round() as i32;
    let s10 = (ry * 10.0 / 17.0).round() as i32;
    for x in -(rx as i32)..=(rx as i32) {
        for y in -(ry as i32)..=(ry as i32) {
            for z in -(rz as i32)..=(rz as i32) {
                let (u, w, q) = (x as f32 / rx, y as f32 / ry, z as f32 / rz);
                // (Fuller below: it hangs.)
                let w2 = if w < 0.0 { w * 0.85 } else { w * 1.1 };
                if u * u + w2 * w2 + q * q > 1.0 {
                    continue;
                }
                let rib = (x + 1000) % rib_every == 0;
                let seam = !rib && (y == -s4 || y == s4 || y == -s10) && (x + 1000) % rib_every > 1;
                rv.put(x + rx as i32, y + ry as i32, z + rz as i32, if seam { B::Vent } else if rib { a(Metal::Bone) } else { a(Metal::Armour) });
            }
        }
    }
    // Its mount on top, and a drip-spike under.
    rv.fill(rx as i32 - 4, rx as i32 + 4, 2 * ry as i32 - 1, 2 * ry as i32 + 2, rz as i32 - 4, rz as i32 + 4, a(Metal::Armour));
    for y in -6..0 {
        let rr = (y + 6) / 2;
        rv.fill(rx as i32 - rr, rx as i32 + rr, y, y, rz as i32 - rr, rz as i32 + rr, a(Metal::Bone));
    }
    rv.anchor = (rx as i32, 2 * ry as i32 + 2);
    hollow(&mut rv);
    (v, rv)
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
    AccModel { chassis: bake(&v), reactor: bake(&rv), vox: v, rvox: rv }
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
}

pub fn pose(a: &dft_sim::swarm::AccView, now: f64) -> Pose {
    let pp = machines::params();
    let (lift_m, sink_m, sway_m, swing_m, ride_m) = (ap(&pp, "lift"), ap(&pp, "sink"), ap(&pp, "sway"), ap(&pp, "swing"), ap(&pp, "ride"));
    let at = |ang: f64, r: f64| (ang.cos() * r, ang.sin() * r);
    let mut fa = a.foot_a;
    let mut fr = a.foot_r;
    let mut lift = [0.0f64; 4];
    let mut body_a = a.a;
    let mut sink = 0.0;
    let mut planted = None;
    let mut sway = 0.0;
    if let Some((leg, from, to, to_r, b0, b1, t0, t1)) = a.stride {
        let p = ((now - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
        // (Lifted slowly, set down fast; the chassis dipping toward the
        // planted feet mid-stride, its reactor swaying after it.)
        let q = p.powf(1.8);
        let l = leg as usize;
        fa[l] = from + (to - from) * q;
        fr[l] = a.foot_r[l] + (to_r - a.foot_r[l]) * q;
        lift[l] = lift_m * (std::f64::consts::PI * p.powf(0.7)).sin().max(0.0);
        body_a = b0 + (b1 - b0) * smooth(p);
        sink = sink_m * (std::f64::consts::PI * p).sin();
        sway = sway_m * (std::f64::consts::PI * 2.0 * p).sin() * (to - from).signum();
        if now >= t1 - 0.8 && now <= t1 + 0.2 {
            planted = Some((at(to, to_r), now - (t1 - 0.8)));
        }
    }
    let feet: [(f64, f64); 4] = std::array::from_fn(|i| at(fa[i], fr[i] + lift[i]));
    let rear = ((feet[0].0 + feet[1].0) / 2.0, (feet[0].1 + feet[1].1) / 2.0);
    let front = ((feet[2].0 + feet[3].0) / 2.0, (feet[2].1 + feet[3].1) / 2.0);
    // (Its length pointed clockwise round the body, so its up is away from
    // the body's centre.)
    let angle = (rear.1 - front.1).atan2(rear.0 - front.0);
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
    let swing = sway + swing_m * (now * 0.6 + a.id as f64).sin();
    Pose { mid: at(body_a, r), angle, facing: -a.facing, feet, folded, planted, swing }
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
    let (thigh, shin) = (ap(&pp, "thigh") as f32, ap(&pp, "shin") as f32);
    let (thigh_w, knee_w, shin_w, foot_w) = (ap(&pp, "thigh_w") as f32, ap(&pp, "knee_w") as f32, ap(&pp, "shin_w") as f32, ap(&pp, "foot_w") as f32);
    let (splay, joint_r) = (api(&pp, "foot_splay").max(1), api(&pp, "joint_r").max(1));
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
        let shade = if far { -1 } else { 0 };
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
        let (dx, dy) = (fx - hx, fy - hy);
        let dist = dx.hypot(dy).max(1e-3);
        // Two-bone: the knee where the thigh and shin meet, on the side away
        // from the ground (a strider's high knee).
        let d = dist.min(thigh + shin - 0.5).max((shin - thigh).abs() + 0.5);
        let a1 = (thigh * thigh + d * d - shin * shin) / (2.0 * d);
        let hgt = (thigh * thigh - a1 * a1).max(0.0).sqrt();
        let (ux, uy) = (dx / dist, dy / dist);
        let (nx, ny) = (-uy, ux);
        let s = if nx * up.0 as f32 + ny * up.1 as f32 > 0.0 { 1.0 } else { -1.0 };
        let knee = (hx + ux * a1 + nx * hgt * s, hy + uy * a1 + ny * hgt * s);
        let seg = |ras: &mut Raster, a0: (f32, f32), a1: (f32, f32), w0: f32, w1: f32| {
            let len = (a1.0 - a0.0).hypot(a1.1 - a0.1).max(1e-3);
            let nn = len.ceil() as i32;
            let (px, py) = (-(a1.1 - a0.1) / len, (a1.0 - a0.0) / len);
            for i in 0..=nn {
                let t = i as f32 / nn as f32;
                let (cx, cy) = (a0.0 + (a1.0 - a0.0) * t, a0.1 + (a1.1 - a0.1) * t);
                let wdt = w0 + (w1 - w0) * t;
                let kk = (wdt / 2.0).ceil() as i32;
                let band = i % 7 == 0;
                for j in -kk..=kk {
                    let o = j as f32 * (wdt / (2.0 * kk.max(1) as f32));
                    let g = unit((leg as u64) << 16 ^ (i as u64) << 5 ^ (j + 16) as u64, 0x1E6) as f32;
                    // (A piston line along its upper side; armour bands.)
                    let c = if band { Metal::Dark.rgb(g) } else if j == kk - 1 { Metal::Light.lit(g, shade) } else if j == -kk { Metal::Armour.lit(g, shade - 1) } else { Metal::Armour.lit(g, shade) };
                    ras.put((cx + px * o).floor(), (cy + py * o).floor(), lin(c));
                }
            }
        };
        seg(ras, (hx, hy), knee, thigh_w, knee_w);
        seg(ras, knee, (fx, fy), shin_w, foot_w);
        // Joint housings at hip and knee; a sinew cable from hip to shin.
        for &(jx, jy, r) in &[(hx, hy, joint_r), (knee.0, knee.1, joint_r)] {
            for j in -r..=r {
                for k in -r..=r {
                    let rr = j * j + k * k;
                    if rr <= r * r {
                        let c = if rr <= 2 { Metal::Dark.rgb(0.2) } else { Metal::Armour.lit(0.5, shade + if k > 0 { 1 } else { 0 }) };
                        ras.put((jx + j as f32).floor(), (jy + k as f32).floor(), lin(c));
                    }
                }
            }
        }
        let mid_shin = (knee.0 + (fx - knee.0) * 0.4, knee.1 + (fy - knee.1) * 0.4);
        for i in 0..=30 {
            let t = i as f32 / 30.0;
            let sag = 5.0 * (std::f32::consts::PI * t).sin();
            let (x, y) = (hx + (mid_shin.0 - hx) * t - up.0 as f32 * sag, hy + (mid_shin.1 - hy) * t - up.1 as f32 * sag);
            ras.put(x.floor(), y.floor(), lin(Metal::Sinew.lit(0.4, shade)));
        }
        // The foot: a splayed pad with claws.
        let side = (up.1 as f32, -up.0 as f32);
        for j in -splay..=splay {
            for k in 0i32..2 {
                let (x, y) = (fx + side.0 * j as f32 + up.0 as f32 * k as f32, fy + side.1 * j as f32 + up.1 as f32 * k as f32);
                ras.put(x.floor(), y.floor(), lin(if k == 0 { Metal::Dark.rgb(0.3) } else { Metal::Armour.lit(0.4, shade) }));
            }
        }
        for &j in &[-splay - 1, 0, splay + 1] {
            let (x, y) = (fx + side.0 * j as f32, fy + side.1 * j as f32);
            ras.put(x.floor(), y.floor(), lin(Metal::Bone.lit(0.6, shade)));
        }
    };
    let mut ras = Raster::new(scr, mid_s, 0.0);
    for leg in [1usize, 3] {
        draw_leg(&mut ras, leg);
    }
    quads += ras.flush(pos, col);
    // The reactor, slung under the chassis on tendons, swinging; its seams
    // glowing with the device (the heart).
    let hang = ap(&pp, "reactor_hang");
    let rtop = (p.mid.0 - up.0 * hang, p.mid.1 - up.1 * hang);
    let ra = p.angle + p.swing;
    let mut ras = Raster::new(scr, to_screen(rtop.0, rtop.1), ra as f32);
    let glow = |q: f64| tier_glow(a.tier, q);
    let heart_q = match a.tier {
        0 => 0.5 - 0.2 * beat_v as f64 * fill as f64,
        1 => 0.55 - 0.1 * beat_v as f64,
        2 => 0.4 - 0.3 * beat_v as f64,
        3 => 0.5 - 0.35 * beat_v as f64,
        _ => 0.4,
    };
    for &(x, y, b, _hi, step, g) in &rpic.cells {
        let c = match b {
            B::M(mm) => mm.lit(g, step as i32),
            B::Vent => {
                if a.tier >= 4 {
                    if y % 3 == 0 { glow(0.3) } else { Metal::Dark.rgb(0.0) }
                } else {
                    mix(Metal::Dark.rgb(0.1), glow(heart_q), (0.35 + 0.65 * fill).min(1.0))
                }
            }
            _ => Metal::Dark.rgb(0.2),
        };
        ras.put(lx(x as f32), y as f32, lin(c));
    }
    quads += ras.flush(pos, col);
    // Its tendons, chassis to reactor.
    let mut ras = Raster::new(scr, mid_s, 0.0);
    let nt = api(&pp, "tendons").max(1);
    let half = (ap(&pp, "reactor_rx") as f32 * 0.55).max(2.0);
    for k in (0..nt).map(|i| if nt == 1 { 0.0 } else { -half + 2.0 * half * i as f32 / (nt - 1) as f32 }) {
        let top = to_world(k, -2.0);
        let rr = (rtop.0 + (ca * (k * 0.4) as f64), rtop.1 + (sa * (k * 0.4) as f64));
        for i in 0..=16 {
            let t = i as f64 / 16.0;
            let (x, y) = (top.0 + (rr.0 - top.0) * t, top.1 + (rr.1 - top.1) * t);
            ras.put(((x - p.mid.0) as f32).floor(), ((y - p.mid.1) as f32).floor(), lin(Metal::Sinew.lit(0.5, -1)));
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
                    0 => if a.burning { FIRE.at(0.32 + 0.15 * (1.0 - beat_v as f64)) } else { Metal::Dark.rgb(0.05) },
                    1 => Metal::Dark.rgb(0.15),
                    2 => FIRE.at(0.15 + 0.3 * (1.0 - beat_v as f64)),
                    3 => PLASMA.at(0.15 + 0.4 * (1.0 - beat_v as f64)),
                    _ => if y % 2 == 0 { FIRE.at(0.32) } else { Metal::Dark.rgb(0.0) },
                }
            }
            _ => Metal::Dark.rgb(0.2),
        };
        ras.put(lx(x as f32), y as f32, lin(c));
    }
    quads += ras.flush(pos, col);
    // The near legs, in front.
    let mut ras = Raster::new(scr, mid_s, 0.0);
    for leg in [0usize, 2] {
        draw_leg(&mut ras, leg);
    }
    quads += ras.flush(pos, col);
    // Lights: the reactor's glow under it, in the tier's colour; the stacks.
    let lcol = tier_glow(a.tier, 0.35);
    let lcol = [lcol[0] * 255.0, lcol[1] * 255.0, lcol[2] * 255.0];
    lights.push((rtop.0 - up.0 * 20.0, rtop.1 - up.1 * 20.0, 110.0, lcol, 0.3 + 0.5 * fill));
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
                    puffs.smoke.push((wx, wy, -(f as f64) * 1.5, (0.4 + 0.9 * beat_v) * if belch { 3.0 } else { 1.0 }, if belch { 1.0 } else { 0.85 }, false));
                }
                1 => puffs.smoke.push((wx, wy, -(f as f64) * 1.0, 0.8 + 0.6 * beat_v, 0.0, true)),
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
        1 => FIRE.at(0.42 + q * 0.25),
        2 => FIRE.at(0.12 + q * 0.5),
        3 => PLASMA.at(q),
        _ => FIRE.at(0.3 + q * 0.3),
    }
}

/// An energy storage ship's size (m): length, height.
pub const SW: usize = 64;
pub const SH: usize = 26;

/// An energy storage ship, a block model (Benjamin, 15 Dec: every machine a
/// 3D model): a ribbed egg-shaped sac, darker as the mass ships are, cell
/// nodules clustered on its flank (lamps, lit with its share of the reserve
/// from the bottom up), a prow with eyes. Baked face on (`pic`).
pub struct ShipModel {
    #[allow(dead_code)]
    pub vox: Vox,
    pub pic: Pic,
}

pub fn ship_vox(seed: u64) -> Vox {
    let mut v = Vox::default();
    let (cx, cy, cz) = (30.0f32, 12.0f32, 9.0f32);
    for x in 0..60i32 {
        for y in 0..24i32 {
            for z in 0..19i32 {
                let (fx, fy, fz) = (x as f32, y as f32, z as f32);
                // (An egg: fuller at the rear.)
                let u = (fx - cx) / if fx < cx { 29.0 } else { 26.0 };
                let w = (fy - cy) / (11.0 - 2.0 * u.max(0.0));
                let q = (fz - cz) / 9.0;
                if u * u + w * w + q * q > 1.0 {
                    continue;
                }
                let rib = ((fx + 2.5 * (fy - cy).abs() / 11.0) % (6.0 + 3.0 * unit(seed, (x / 8) as u64) as f32)) < 1.0;
                v.put(x, y, z, B::M(if rib { Metal::Bone } else { Metal::Sinew }));
            }
        }
    }
    // Cell nodules on its near flank, in clusters, the lower two thirds.
    for ci in 0..12u64 {
        let nx = 6.0 + 44.0 * unit(seed, 100 + ci) as f32;
        let ny = 4.0 + 10.0 * unit(seed, 200 + ci) as f32;
        let n = 2 + (4.0 * unit(seed, 300 + ci)) as i32;
        for k in 0..n {
            let s = 1 + (3.0 * unit(seed, 400 + ci * 9 + k as u64)) as i32;
            let ox = (nx + (unit(seed, 500 + ci * 9 + k as u64) as f32 - 0.5) * 6.0) as i32;
            let oy = (ny + (unit(seed, 600 + ci * 9 + k as u64) as f32 - 0.5) * 3.0) as i32;
            for dy in 0..s {
                for dx in 0..s {
                    let (x, y) = (ox + dx, oy + dy);
                    // The front-most block of that column becomes a nodule.
                    if let Some(z) = (0..19).rev().find(|&z| v.has(x, y, z)) {
                        v.put(x, y, z, B::Lamp);
                    }
                }
            }
        }
    }
    // The prow: a head at the front, eyes in the swarm's light.
    for x in 54..62i32 {
        let u = (x as f32 - 54.0) / 8.0;
        let hh = 3.5 * (1.0 - u * u).max(0.0) + 0.5;
        for y in 9..16i32 {
            if (y as f32 - 12.5).abs() > hh {
                continue;
            }
            for z in 6..13 {
                v.put(x, y, z, B::M(Metal::Armour));
            }
        }
    }
    for &(x, y) in &[(57, 13), (59, 12), (57, 11)] {
        v.put(x, y, 13, B::Eye);
    }
    v.anchor = (30, 12);
    hollow(&mut v);
    v
}

pub fn ship_model(seed: u64) -> ShipModel {
    let v = ship_vox(seed);
    let (cells, socks) = vox_turn(&v, 0, seed);
    ShipModel { pic: Pic { cells: cells.into_iter().map(|c| (c.0, c.1, c.2, c.3, c.4, c.5)).collect(), socks }, vox: v }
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
    let spacing = 76.0 / alt.max(1.0);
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
        let (ylo, yhi) = sm.pic.cells.iter().fold((i32::MAX, i32::MIN), |m, c| (m.0.min(c.1), m.1.max(c.1)));
        let span = (yhi - ylo).max(1) as f32;
        let (nlo, nhi) = sm.pic.cells.iter().filter(|c| c.2 == B::Lamp).fold((i32::MAX, i32::MIN), |m, c| (m.0.min(c.1), m.1.max(c.1)));
        let nspan = (nhi - nlo).max(1) as f32;
        let mut ras = Raster::new(scr, to_screen(c.0, c.1), ang);
        let grow_y = ylo as f32 + grown * (span + 2.0);
        for &(x, y, b, _hi, step, g) in &sm.pic.cells {
            if y as f32 > grow_y + 2.0 * unit(x as u64, k as u64) as f32 - 1.0 {
                continue;
            }
            let col3 = match b {
                B::M(mm) => {
                    let c3 = mm.lit(g, step as i32);
                    [c3[0] * 0.72, c3[1] * 0.72, c3[2] * 0.72]
                }
                B::Lamp => {
                    // (Lit below the fill line, which wobbles a block.)
                    let wob = (real_t * 0.9 + x as f64 * 0.4 + k as f64).sin() as f32;
                    let level = nlo as f32 + fill * (nspan + 1.0);
                    if fill > 0.01 && (y as f32) < level + wob {
                        let dith = if unit(((x + 400) as u64) << 12 ^ (y + 400) as u64, k as u64 ^ 0x77) > 0.5 { 0.85 } else { 1.0 };
                        [lc[0] * lamp * dith, lc[1] * lamp * dith, lc[2] * lamp * dith]
                    } else {
                        [0.06, 0.07, 0.07]
                    }
                }
                B::Eye => if grown >= 1.0 { [lc[0] * lamp, lc[1] * lamp, lc[2] * lamp] } else { [0.06, 0.07, 0.07] },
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
    // Sinew moorings between neighbours, sagging.
    let mut ras = Raster::new(scr, Vec2::ZERO, 0.0);
    let origin = to_screen(0.0, 0.0);
    let _ = origin;
    for k in 1..ends.len() {
        let (a0, a1) = (ends[k - 1].1, ends[k].0);
        let len = (a1.0 - a0.0).hypot(a1.1 - a0.1);
        let steps = (len / 1.0) as i32;
        for s in 0..=steps {
            let t = s as f64 / steps.max(1) as f64;
            let (x, y) = (a0.0 + (a1.0 - a0.0) * t, a0.1 + (a1.1 - a0.1) * t);
            let rr = x.hypot(y).max(1.0);
            let sag = 4.0 * (std::f64::consts::PI * t).sin();
            let (x, y) = (x - x / rr * sag, y - y / rr * sag);
            let sp = to_screen(x, y);
            let mut r1 = Raster::new(scr, sp, 0.0);
            r1.put(-0.5, -0.5, lin(Metal::Sinew.lit(0.4, -1)));
            quads += r1.flush(pos, col);
        }
    }
    let _ = &mut ras;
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
        let (v1, r1) = acc_vox(dseed, 0, &p.with(&[("accumulator.length", 220.0), ("accumulator.reactor_rx", 34.0)]));
        let grew = span(&v1, |c| c.0) - span(&v0, |c| c.0);
        assert!((grew - 50).abs() <= 3, "length: grew {grew} for 50");
        assert!(span(&r1, |c| c.0) > span(&r0, |c| c.0), "the reactor's size");
        let tall = p.with(&[("accumulator.hull_h_min", 40.0), ("accumulator.hull_h_max", 40.0)]);
        let (v2, _) = acc_vox(dseed, 0, &tall);
        let top = |v: &Vox| v.cells.iter().filter(|(_, b)| matches!(b, B::M(Metal::Light))).map(|(c, _)| c.1).max().unwrap();
        assert!(top(&v2) >= 40, "the hull's height: rim at {}", top(&v2));
        assert_eq!(acc_hips(&p.with(&[("accumulator.hip_inset", 30.0)]))[0], 30);
    }
}
