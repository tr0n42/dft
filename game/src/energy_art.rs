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

/// Its length and its picture's height (m), how far its belly rides over
/// the ground standing, and its legs' two lengths.
pub const LEN: usize = 200;
pub const H: usize = 100;
const BELLY_M: f64 = 34.0;
const THIGH_M: f32 = 30.0;
const SHIN_M: f32 = 30.0;
/// The shell's rear and front ends (picture x), its belly's line, and its
/// hips (picture x), rear to front.
const SX0: f32 = 6.0;
const SX1: f32 = 178.0;
const BELLY_Y: i32 = 9;
const HIPS: [f32; 4] = [30.0, 64.0, 114.0, 150.0];

/// What a cell of the body is.
#[derive(Clone, Copy, PartialEq)]
enum K {
    Air,
    Plate,
    Lip,
    Seam,
    Rib,
    RibTop,
    Spine,
    Slit,
    Sinew,
    Vessel,
    Crack,
    Horn,
    Mouth,
    Skirt,
    Pore,
}

/// A painted body: each cell's kind and colour (sRGB, bottom row first),
/// and where its live parts are.
pub struct Design {
    w: usize,
    h: usize,
    kind: Vec<K>,
    col: Vec<[f32; 3]>,
    /// Slit cells: (x, y, depth 1 at a slit's deep middle, the share of the
    /// flank's height it sits at, the slit it belongs to).
    slits: Vec<(i32, i32, f32, f32, u16)>,
    /// Plate and rib cells beside a slit: (cell index, the slit cell's index
    /// in `slits`), lit by it.
    rims: Vec<(usize, usize)>,
    /// The heart's cracks, and the band across it.
    cracks: Vec<(i32, i32)>,
    band: Vec<(i32, i32)>,
    /// Stack mouths (picture x, y of the mouth's top, mouth width).
    pub stacks: Vec<(f32, f32, f32)>,
    /// Where the neck leaves the shell, the hatch cells leave by, the heart's
    /// middle (picture x, y).
    neck: (f32, f32),
    hatch: (f32, f32),
    heart: (f32, f32),
}

fn top(x: f32) -> f32 {
    let u = ((x - (SX0 + SX1) / 2.0) / ((SX1 - SX0) / 2.0)).clamp(-1.0, 1.0);
    // (A turtle's back: fuller toward the rear, the front falling to the neck.)
    let skew = 1.0 - 0.18 * u;
    BELLY_Y as f32 + 4.0 + 44.0 * skew * (1.0 - u * u).max(0.0).powf(0.6)
}

/// Paint the body for device tier `tier`.
pub fn design(tier: u8) -> Design {
    let (w, h) = (LEN, H);
    let mut kind = vec![K::Air; w * h];
    let idx = |x: i32, y: i32| -> Option<usize> {
        if x < 0 || y < 0 || x as usize >= w || y as usize >= h {
            None
        } else {
            Some(y as usize * w + x as usize)
        }
    };
    let set = |kind: &mut Vec<K>, x: i32, y: i32, k: K| {
        if let Some(i) = idx(x, y) {
            kind[i] = k;
        }
    };
    let get = |kind: &Vec<K>, x: i32, y: i32| -> K { idx(x, y).map_or(K::Air, |i| kind[i]) };
    let n = |a: i64, b: i64| unit(a as u64 ^ 0xC0FF, b as u64);
    // The carapace: scale plates in rows that follow the dome.
    for x in SX0 as i32..=SX1 as i32 {
        let t = top(x as f32);
        // A scalloped skirt edge over the hips.
        let skirt = BELLY_Y - 1 - (((x as f32 * 0.31).sin() * 1.5) as i32).max(0);
        for y in skirt..=t as i32 {
            let d = t - y as f32;
            let ph = 7.0 + 2.5 * n(x as i64 / 23, 1) as f32;
            let r = ((d + 1.5 * n(x as i64 / 9, 2) as f32) / ph).floor() as i64;
            let yy = (d + 1.5 * n(x as i64 / 9, 2) as f32).rem_euclid(ph);
            // (Joints few and uneven, as overlapping scales have: not bricks.)
            let seg = 18.0 + 16.0 * n(r, 3) as f32;
            let jx = x as f32 + r as f32 * 13.0 + 6.0 * n(r * 7 + (x as i64) / 40, 8) as f32;
            let joint = (jx / seg).fract() < 1.0 / seg && yy > 1.5;
            let k = if y < BELLY_Y + 2 {
                K::Skirt
            } else if yy < 1.0 {
                K::Lip
            } else if yy >= ph - 1.0 || joint {
                K::Seam
            } else {
                K::Plate
            };
            set(&mut kind, x, y, k);
        }
    }
    // Sinew loops sagging between the hips (no slab under it).
    for pair in [(HIPS[0], HIPS[1]), (HIPS[1], HIPS[2]), (HIPS[2], HIPS[3])] {
        let (a, b) = pair;
        for x in a as i32..=b as i32 {
            let u = (x as f32 - a) / (b - a);
            let sag = 4.0 * (std::f32::consts::PI * u).sin();
            let y = (BELLY_Y as f32 - 1.0 - sag) as i32;
            set(&mut kind, x, y, K::Sinew);
            set(&mut kind, x, y + 1, K::Sinew);
        }
    }
    // Arched rib hoops: up the flank and sweeping back, closer toward the
    // rear, tapering.
    let mut xb = 22.0f32;
    let mut k = 0;
    while xb < 168.0 {
        for i in 0..60 {
            let s = i as f32 / 60.0;
            let x = xb - 9.0 * s * s;
            let t = top(x);
            let y = BELLY_Y as f32 + 2.0 + s * (t - BELLY_Y as f32 - 6.0);
            let wdt = (3.0 - 2.0 * s).round() as i32;
            for dx in 0..wdt.max(1) {
                set(&mut kind, x as i32 - dx, y as i32, K::Rib);
            }
            set(&mut kind, x as i32 + 1, y as i32, K::RibTop);
            if s > 0.85 {
                break;
            }
        }
        xb += 10.0 + 8.0 * n(k, 4) as f32 * (0.6 + 0.4 * xb / 168.0);
        k += 1;
    }
    // Slits between the plates on the lower flank, irregular, 1-3 wide.
    let mut slits = Vec::new();
    let flank_lo = BELLY_Y as f32 + 3.0;
    for si in 0..34u64 {
        let x0 = 18.0 + 150.0 * n(si as i64, 10) as f32;
        let t = top(x0);
        let hf = (n(si as i64, 11) as f32).powf(1.3) * 0.62;
        let y0 = flank_lo + hf * (t - flank_lo);
        let len = 4.0 + 7.0 * n(si as i64, 12) as f32;
        let wdt = 1.0 + 2.0 * n(si as i64, 13) as f32;
        for i in 0..(len as i32) {
            let u = i as f32 / len - 0.5;
            let half = (wdt * (1.0 - 4.0 * u * u)).max(0.6);
            let x = (x0 + i as f32) as i32;
            let yc = y0 - u * 2.0;
            for dy in -(half as i32)..=(half as i32) {
                let y = (yc + dy as f32) as i32;
                if !matches!(get(&kind, x, y), K::Plate | K::Lip | K::Seam) {
                    continue;
                }
                let depth = (1.0 - 2.0 * u.abs()) * (1.0 - dy.abs() as f32 / (half + 1.0));
                set(&mut kind, x, y, K::Slit);
                slits.push((x, y, depth.clamp(0.0, 1.0), ((y as f32 - flank_lo) / (top(x as f32) - flank_lo)).clamp(0.0, 1.0), si as u16));
            }
        }
    }
    // The heart: a vessel bulging from the back between x 96 and 132, cracks
    // across it.
    let (hx0, hx1) = (96.0f32, 132.0f32);
    let mut cracks = Vec::new();
    let mut band = Vec::new();
    for x in hx0 as i32..=hx1 as i32 {
        let u = (x as f32 - (hx0 + hx1) / 2.0) / ((hx1 - hx0) / 2.0);
        let bulge = 9.0 * (1.0 - u * u).max(0.0).powf(0.6);
        let t = top(x as f32);
        for y in (t - 6.0) as i32..=(t + bulge) as i32 {
            set(&mut kind, x, y, K::Vessel);
        }
        let mid = (t + bulge * 0.45) as i32;
        for y in mid - 1..=mid + 1 {
            band.push((x, y));
        }
    }
    for c in 0..4u64 {
        let mut x = hx0 + 6.0 + 8.0 * c as f32 + 3.0 * n(c as i64, 20) as f32;
        let t = top(x);
        let mut y = t - 4.0;
        for i in 0..18 {
            if get(&kind, x as i32, y as i32) == K::Vessel {
                set(&mut kind, x as i32, y as i32, K::Crack);
                cracks.push((x as i32, y as i32));
            }
            y += 1.0;
            x += if n(c as i64 * 31 + i, 21) < 0.5 { -1.0 } else { 1.0 } * (n(c as i64 * 37 + i, 22) as f32).round();
        }
    }
    // A crest of bone spines along the back, leaning back.
    let mut sx = 26.0f32;
    let mut j = 0;
    while sx < 166.0 {
        if !(hx0 - 2.0..hx1 + 2.0).contains(&sx) {
            let t = top(sx);
            let tall = 3 + (3.0 * n(j, 30)) as i32;
            for i in 0..tall {
                let lean = (i as f32 * 0.4) as i32;
                set(&mut kind, sx as i32 - lean, t as i32 + 1 + i, K::Spine);
                if i < tall / 2 {
                    set(&mut kind, sx as i32 - lean + 1, t as i32 + 1 + i, K::Spine);
                }
            }
        }
        sx += 8.0 + 4.0 * n(j, 31) as f32;
        j += 1;
    }
    // Horn stacks: thick at the base, curving back, flared sooted mouths.
    let mut stacks = Vec::new();
    for (si, &bx) in [44.0f32, 60.0, 76.0].iter().enumerate() {
        let base = top(bx) - 3.0;
        let tall = 30.0 + 6.0 * si as f32;
        let steps = tall as i32;
        let mut tip = (bx, base, 5.0);
        for i in 0..steps {
            let f = i as f32 / steps as f32;
            let cx = bx - 12.0 * f * f;
            let cy = base + i as f32;
            let r = 4.5 - 2.5 * f + if f > 0.9 { 1.5 * (f - 0.9) / 0.1 } else { 0.0 };
            for dx in -(r as i32)..=(r as i32) {
                let mouth = f > 0.9 && dx.abs() < r as i32;
                set(&mut kind, (cx + dx as f32) as i32, cy as i32, if mouth { K::Mouth } else { K::Horn });
            }
            tip = (cx, cy, 2.0 * r);
        }
        stacks.push((tip.0, tip.1 + 1.0, tip.2));
    }
    // The hatch the cells leave by: a pore on the back.
    let hatch = (146.0f32, top(146.0));
    for dx in -1..=1 {
        set(&mut kind, hatch.0 as i32 + dx, hatch.1 as i32, K::Pore);
    }
    // Rims: plate and rib cells within two blocks of a slit.
    let mut rims = Vec::new();
    for (si, &(x, y, _, _, _)) in slits.iter().enumerate() {
        for dy in -2..=2 {
            for dx in -2..=2 {
                if let Some(i) = idx(x + dx, y + dy) {
                    if matches!(kind[i], K::Plate | K::Lip | K::Rib | K::RibTop | K::Seam) {
                        rims.push((i, si));
                    }
                }
            }
        }
    }
    // Paint: the machine palette lit from above, grime toward the belly,
    // soot under the stacks.
    let mut col = vec![[0.0f32; 3]; w * h];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let i = y as usize * w + x as usize;
            let k = kind[i];
            if k == K::Air {
                continue;
            }
            let g = unit(((x as u64) << 20) ^ y as u64, 0xACC) as f32;
            let up = get(&kind, x, y + 1) == K::Air;
            let down = get(&kind, x, y - 1) == K::Air;
            let step = if up { 1 } else if down { -1 } else { 0 };
            let mut c = match k {
                K::Plate => Metal::Armour.lit(g, step),
                K::Lip => Metal::Armour.lit(g, step.max(0) + 1),
                K::Seam => Metal::Dark.rgb(g),
                K::Rib => Metal::Bone.lit(g, step.min(0)),
                K::RibTop => Metal::Light.lit(g, 0),
                K::Spine => Metal::Bone.lit(g, step),
                K::Slit => Metal::Dark.rgb(g * 0.4),
                K::Sinew => Metal::Sinew.lit(g, -1),
                K::Vessel => Metal::Armour.lit(g, step - 1),
                K::Crack => Metal::Dark.rgb(0.1),
                K::Horn => if (y / 4) % 2 == 0 { Metal::Bone.lit(g, step.min(0)) } else { Metal::Armour.lit(g, step) },
                K::Mouth => Metal::Dark.rgb(0.05),
                K::Skirt => Metal::Armour.lit(g, -1),
                K::Pore => Metal::Dark.rgb(0.0),
                K::Air => [0.0; 3],
            };
            // Grime toward the belly; soot below the stacks.
            let t = top(x as f32).max(1.0);
            let grime = 0.72 + 0.28 * ((y as f32 - BELLY_Y as f32) / (t - BELLY_Y as f32)).clamp(0.0, 1.0);
            let soot = stacks.iter().map(|s| {
                let dx = (x as f32 - s.0 - 6.0).abs();
                if dx < 5.0 && y as f32 > t - 22.0 { (1.0 - dx / 5.0) * unit(x as u64, y as u64 / 3) as f32 } else { 0.0 }
            }).fold(0.0f32, f32::max);
            let f = grime * (1.0 - 0.35 * soot);
            if !matches!(k, K::Slit | K::Crack | K::Mouth | K::Pore) {
                c = [c[0] * f, c[1] * f, c[2] * f];
            }
            col[i] = c;
        }
    }
    let _ = tier;
    Design { w, h, kind, col, slits, rims, cracks, band, stacks, neck: (SX1 - 2.0, 24.0), hatch: (hatch.0, hatch.1 + 1.0), heart: ((hx0 + hx1) / 2.0, top((hx0 + hx1) / 2.0) + 4.0) }
}

/// The painted bodies, by tier (painted once each).
static DESIGNS: std::sync::LazyLock<std::sync::Mutex<HashMap<u8, std::sync::Arc<Design>>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

pub fn design_for(tier: u8) -> std::sync::Arc<Design> {
    DESIGNS.lock().unwrap().entry(tier).or_insert_with(|| std::sync::Arc::new(design(tier))).clone()
}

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

/// Where it is at game time `now`.
pub struct Pose {
    pub mid: (f64, f64),
    pub angle: f64,
    pub facing: f32,
    pub feet: [(f64, f64); 4],
    pub folded: f32,
    /// A foot just planted (for its dust): its world point and how long ago.
    pub planted: Option<((f64, f64), f64)>,
}

pub fn pose(a: &dft_sim::swarm::AccView, now: f64) -> Pose {
    let at = |ang: f64, r: f64| (ang.cos() * r, ang.sin() * r);
    let mut fa = a.foot_a;
    let mut fr = a.foot_r;
    let mut lift = [0.0f64; 4];
    let mut body_a = a.a;
    let mut sink = 0.0;
    let mut planted = None;
    if let Some((leg, from, to, to_r, b0, b1, t0, t1)) = a.stride {
        let p = ((now - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
        // (Lifted slowly, set down fast; the body sinking toward the planted
        // diagonal mid-stride and rising again.)
        let q = p.powf(1.8);
        let l = leg as usize;
        fa[l] = from + (to - from) * q;
        fr[l] = a.foot_r[l] + (to_r - a.foot_r[l]) * q;
        lift[l] = 7.0 * (std::f64::consts::PI * p.powf(0.7)).sin().max(0.0);
        body_a = b0 + (b1 - b0) * smooth(p);
        sink = 2.5 * (std::f64::consts::PI * p).sin();
        if now >= t1 - 0.8 && now <= t1 + 0.2 {
            planted = Some((at(to, to_r), now - (t1 - 0.8)));
        }
    }
    let feet: [(f64, f64); 4] = std::array::from_fn(|i| at(fa[i], fr[i] + lift[i]));
    let rear = ((feet[0].0 + feet[1].0) / 2.0, (feet[0].1 + feet[1].1) / 2.0);
    let front = ((feet[2].0 + feet[3].0) / 2.0, (feet[2].1 + feet[3].1) / 2.0);
    // (Its length pointed clockwise round the body, so its picture's up is
    // away from the body's centre.)
    let angle = (rear.1 - front.1).atan2(rear.0 - front.0);
    let ground = fr.iter().sum::<f64>() / 4.0;
    let breath = beat(a.tier, now, a.id) as f64;
    let mut r = ground + BELLY_M - BELLY_Y as f64 + H as f64 / 2.0 - sink + breath * 1.0;
    let mut folded = 0.0f32;
    if now < a.landed {
        // Carried down from the mother swarm, folded, at landfall.
        let t = ((now - a.dropped) / (a.landed - a.dropped).max(1e-3)).clamp(0.0, 1.0);
        let high = a.mother_r - 20.0;
        r = high + (r - high) * smooth(t);
        folded = (1.0 - ((t - 0.8) / 0.2).clamp(0.0, 1.0)) as f32;
    } else if now < a.landed + 1.5 {
        // Its weight settling on touchdown.
        r -= 3.0 * (std::f64::consts::PI * (now - a.landed) / 1.5).sin();
    }
    Pose { mid: at(body_a, r), angle, facing: -a.facing, feet, folded, planted }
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
fn tier_glow(tier: u8, q: f64) -> [f32; 3] {
    match tier {
        0 => FIRE.at(q),
        1 => FIRE.at(0.42 + q * 0.25),
        2 => FIRE.at(0.12 + q * 0.5),
        3 => PLASMA.at(q),
        _ => FIRE.at(0.3 + q * 0.3),
    }
}

/// Draw it: the far legs, its body, the near legs, its head, its couriers.
/// Lights into `lights` (world x, y, reach, colour 0-255, intensity); what to
/// pour into `puffs`. Returns the blocks drawn.
#[allow(clippy::too_many_arguments)]
pub fn draw(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, a: &dft_sim::swarm::AccView, now: f64, real_t: f64, lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>, lights: &mut Vec<(f64, f64, f64, [f32; 3], f32)>, puffs: &mut Puffs) -> usize {
    let p = pose(a, now);
    let d = design_for(a.tier);
    let f = p.facing;
    let (ca, sa) = (p.angle.cos(), p.angle.sin());
    let (w, h) = (d.w as f32, d.h as f32);
    // Picture (x, y) to the body's frame (m from its middle) and to the world.
    let local = |x: f32, y: f32| -> (f32, f32) {
        let lx = x - w / 2.0;
        (if f < 0.0 { -lx - 1.0 } else { lx }, y - h / 2.0)
    };
    let to_world = |x: f32, y: f32| -> (f64, f64) {
        let (lx, ly) = local(x, y);
        let (lx, ly) = (lx as f64 + 0.5, ly as f64 + 0.5);
        (p.mid.0 + lx * ca - ly * sa, p.mid.1 + lx * sa + ly * ca)
    };
    let beat_v = beat(a.tier, now, a.id);
    let fill = eased_charge(a.id, a.charge.max(if a.burning { 0.12 } else { 0.0 }), real_t);
    let glow_lvl = (fill * 0.85 + 0.15 * beat_v * a.burning as i32 as f32).clamp(0.0, 1.0);
    let mut quads = 0;
    let mid_s = to_screen(p.mid.0, p.mid.1);
    // Legs: hip (picture) to foot (world).
    let hips_w: [(f64, f64); 4] = std::array::from_fn(|leg| {
        let hx = HIPS[if f > 0.0 { 3 - leg } else { leg }];
        to_world(hx, BELLY_Y as f32 - 1.0)
    });
    let draw_leg = |ras: &mut Raster, leg: usize| {
        let far = leg % 2 == 1;
        let shade = if far { -1 } else { 0 };
        let hip = hips_w[leg];
        let foot = if p.folded > 0.0 {
            let tuck = (hip.0 - (p.mid.0 - hip.0) * 0.0, hip.1);
            let wgt = p.folded as f64;
            let dn = (ca * 0.0 + sa * 1.0, -ca * 1.0 + sa * 0.0);
            let tucked = (tuck.0 + dn.0 * 8.0, tuck.1 + dn.1 * 8.0);
            (p.feet[leg].0 * (1.0 - wgt) + tucked.0 * wgt, p.feet[leg].1 * (1.0 - wgt) + tucked.1 * wgt)
        } else {
            p.feet[leg]
        };
        let rel = |q: (f64, f64)| ((q.0 - p.mid.0) as f32, (q.1 - p.mid.1) as f32);
        let (hx, hy) = rel(hip);
        let (fx, fy) = rel(foot);
        let (dx, dy) = (fx - hx, fy - hy);
        let dist = dx.hypot(dy).max(1e-3);
        let along = (dist / 2.0).min((THIGH_M + SHIN_M) / 2.0 - 0.01);
        let bend = (THIGH_M * THIGH_M - along * along).max(0.0).sqrt();
        // Knees forward on the front legs, back on the hind (front = toward
        // the head).
        let head_dir = (ca as f32 * f, sa as f32 * f);
        let front = (hx * head_dir.0 + hy * head_dir.1) > 0.0;
        let (nx, ny) = (-dy / dist, dx / dist);
        let s = if (nx * head_dir.0 + ny * head_dir.1 > 0.0) == front { 1.0 } else { -1.0 };
        let knee = (hx + dx / 2.0 + nx * bend * s, hy + dy / 2.0 + ny * bend * s);
        let seg = |ras: &mut Raster, a0: (f32, f32), a1: (f32, f32), w0: f32, w1: f32, band: bool| {
            let len = (a1.0 - a0.0).hypot(a1.1 - a0.1).max(1e-3);
            let nn = len.ceil() as i32;
            let (px, py) = (-(a1.1 - a0.1) / len, (a1.0 - a0.0) / len);
            for i in 0..=nn {
                let t = i as f32 / nn as f32;
                let (cx, cy) = (a0.0 + (a1.0 - a0.0) * t, a0.1 + (a1.1 - a0.1) * t);
                let wdt = w0 + (w1 - w0) * t;
                let kk = (wdt / 2.0).ceil() as i32;
                let ring = band && i % 5 == 0;
                for j in -kk..=kk {
                    let o = j as f32 * (wdt / (2.0 * kk.max(1) as f32));
                    let g = unit((leg as u64) << 16 ^ (i as u64) << 5 ^ (j + 16) as u64, 0x1E6) as f32;
                    let edge = j == -kk;
                    let c = if ring { Metal::Dark.rgb(g) } else if edge { Metal::Armour.lit(g, shade - 1) } else if j == kk { Metal::Armour.lit(g, shade + 1) } else { Metal::Armour.lit(g, shade) };
                    ras.put((cx + px * o).floor(), (cy + py * o).floor(), lin(c));
                }
            }
        };
        seg(ras, (hx, hy), knee, 13.0, 10.0, true);
        seg(ras, knee, (fx, fy), 9.0, 7.0, true);
        // The knee's bone knuckle, and the foot's pad.
        for j in -2..=2 {
            for k2 in -2..=2 {
                if j * j + k2 * k2 <= 6 {
                    ras.put((knee.0 + j as f32).floor(), (knee.1 + k2 as f32).floor(), lin(Metal::Bone.lit(0.5, shade + if k2 > 0 { 1 } else { 0 })));
                }
            }
        }
        let up = ((p.mid.0 / p.mid.0.hypot(p.mid.1).max(1.0)) as f32, (p.mid.1 / p.mid.0.hypot(p.mid.1).max(1.0)) as f32);
        let side = (up.1, -up.0);
        for j in -5i32..=5 {
            for k2 in 0i32..3 {
                let x = fx + side.0 * j as f32 + up.0 * k2 as f32;
                let y = fy + side.1 * j as f32 + up.1 * k2 as f32;
                let c = if k2 == 0 { Metal::Dark.rgb(0.3) } else if k2 == 2 && j.abs() < 5 { Metal::Armour.lit(0.4, shade + 1) } else { Metal::Sinew.lit(0.4, shade - 1) };
                ras.put(x.floor(), y.floor(), lin(c));
            }
        }
    };
    // The far legs, behind the body.
    let mut ras = Raster::new(scr, mid_s, 0.0);
    for leg in [1usize, 3] {
        draw_leg(&mut ras, leg);
    }
    quads += ras.flush(pos, col);
    // The body, onto the grid.
    let mut ras = Raster::new(scr, mid_s, p.angle as f32);
    // Lit share of each slit cell, for its rims.
    let mut lit: Vec<f32> = vec![0.0; d.slits.len()];
    let pal = |q: f64| tier_glow(a.tier, q);
    for (i, &(x, y, depth, hf, sid)) in d.slits.iter().enumerate() {
        // (The warmth reaches up the flank as the buffer fills; at the top
        // tier it marches in toward the heart.)
        let churn = 0.05 * ((real_t * 0.7 + sid as f64 * 1.3).sin() as f32);
        let mut m = ((glow_lvl - hf + churn) / 0.08).clamp(0.0, 1.0);
        if a.tier >= 4 {
            let toward = if (x as f32) < d.heart.0 { 1.0 } else { -1.0 };
            let wave = 0.6 + 0.4 * ((x as f64 * 0.12 * toward as f64 - real_t * 1.2).sin() as f32);
            m *= wave;
        }
        lit[i] = m;
        let dither = if unit(((x as u64) << 20) ^ y as u64, 0x5117) > 0.5 { 0.08 } else { 0.0 };
        let q = (0.62 - 0.42 * depth as f64 * (0.75 + 0.25 * beat_v as f64) + dither).clamp(0.05, 0.95);
        let c = mix(d.col[y as usize * d.w + x as usize], pal(q), m);
        let (lx, ly) = local(x as f32, y as f32);
        ras.put(lx, ly, lin(c));
    }
    let mut tint: HashMap<usize, (f32, [f32; 3])> = HashMap::new();
    for &(ci, si) in &d.rims {
        let m = lit[si];
        if m > 0.0 {
            let e = tint.entry(ci).or_insert((0.0, pal(0.4)));
            e.0 = e.0.max(m * 0.22);
        }
    }
    for y in 0..d.h {
        for x in 0..d.w {
            let i = y * d.w + x;
            let k = d.kind[i];
            if matches!(k, K::Air | K::Slit) {
                continue;
            }
            let mut c = d.col[i];
            if let Some(&(m, g)) = tint.get(&i) {
                c = mix(c, g, m);
            }
            let (lx, ly) = local(x as f32, y as f32);
            ras.put(lx, ly, lin(c));
        }
    }
    // The heart's cracks and band, by tier, eased with the beat.
    for (ci, &(x, y)) in d.cracks.iter().enumerate() {
        let c = match a.tier {
            0 => continue,
            1 => FIRE.at(0.58 - 0.08 * beat_v as f64),
            2 => FIRE.at(0.38 - 0.24 * beat_v as f64),
            3 => {
                // (A white flash now and then on a crack, fading through the
                // plasma's steps.)
                let k = (real_t * 0.8 + ci as f64 * 0.37).floor();
                let since = real_t * 0.8 + ci as f64 * 0.37 - k;
                let q = if unit(k as u64, ci as u64) > 0.7 { (since / 0.5).min(0.55) } else { 0.5 };
                PLASMA.at(q)
            }
            _ => Metal::Dark.rgb(0.0),
        };
        let (lx, ly) = local(x as f32, y as f32);
        ras.put(lx, ly, lin(c));
    }
    if a.tier >= 4 {
        for &(x, y) in &d.band {
            let (lx, ly) = local(x as f32, y as f32);
            ras.put(lx, ly, lin(FIRE.at(0.32 + 0.1 * (1.0 - beat_v as f64))));
        }
    }
    // The stacks' fire, deep in their mouths, rising with the beat.
    if a.burning {
        for &(sx, sy, mw) in &d.stacks {
            let rise = 1.0 + 2.5 * beat_v;
            for i in 0..4 {
                let fi = i as f32;
                if fi > rise {
                    break;
                }
                let fade = (rise - fi).min(1.0);
                for dx in -((mw / 2.0 - 1.0) as i32)..=((mw / 2.0 - 1.0) as i32) {
                    let q = 0.32 + 0.12 * fi as f64 + 0.05 * (dx.abs() as f64);
                    let c = mix(Metal::Dark.rgb(0.05), FIRE.at(q), fade);
                    let (lx, ly) = local(sx + dx as f32, sy - 1.0 + fi);
                    ras.put(lx, ly, lin(c));
                }
            }
        }
    }
    quads += ras.flush(pos, col);
    // The near legs, in front.
    let mut ras = Raster::new(scr, mid_s, 0.0);
    for leg in [0usize, 2] {
        draw_leg(&mut ras, leg);
    }
    quads += ras.flush(pos, col);
    // The head: on vertebrae from the shell's front, lowered, swaying with the
    // beat, dipping with its mandibles parted as fuel arrives.
    let arriving = a.trips.iter().any(|&(up, _, t1, _)| !up && now > t1 - 2.5 && now < t1 + 0.5);
    let open = if arriving { 1.0f32 } else { 0.0 };
    let sway = beat_v * 1.0;
    let mut ras = Raster::new(scr, mid_s, p.angle as f32);
    let (nx, ny) = d.neck;
    let hx = nx + 20.0;
    let hy = ny - 10.0 - 2.0 * open + sway;
    for v in 0..4 {
        let t = v as f32 / 4.0;
        let (cx, cy) = (nx + (hx - 6.0 - nx) * t, ny + (hy + 6.0 - ny) * t);
        for dx in -3i32..=3 {
            for dy in -3i32..=3 {
                if dx * dx + dy * dy <= 8 {
                    let g = unit(v as u64 * 97 + (dx + 4) as u64 * 9 + (dy + 4) as u64, 0xBEE) as f32;
                    let c = if dy == 3 { Metal::Bone.lit(g, 1) } else { Metal::Bone.lit(g, if dy < -1 { -1 } else { 0 }) };
                    let (lx, ly) = local(cx + dx as f32, cy + dy as f32);
                    ras.put(lx, ly, lin(c));
                }
            }
        }
    }
    for dx in -15i32..=15 {
        for dy in -11i32..=11 {
            let u = dx as f32 / 15.0;
            let v = dy as f32 / 11.0;
            if u * u + v * v > 1.0 {
                continue;
            }
            let g = unit((dx + 20) as u64 * 41 + (dy + 20) as u64, 0x4EAD) as f32;
            let mut c = Metal::Armour.lit(g, if dy > 8 { 1 } else if dy < -6 { -1 } else { 0 });
            // The brow: a heavy ridge.
            if (dy == 4 || dy == 5) && dx > -9 {
                c = Metal::Light.lit(g, 0);
            }
            let (lx, ly) = local(hx + dx as f32, hy + dy as f32);
            ras.put(lx, ly, lin(c));
        }
    }
    // Eyes: a cluster of 2x2 under the brow, a slow scan of light across them.
    let eyes: [(i32, i32); 9] = [(-6, 1), (-2, 2), (2, 1), (6, 2), (-4, -2), (0, -1), (4, -2), (8, -1), (10, 1)];
    for (ei, &(ex, ey)) in eyes.iter().enumerate() {
        let scan = (0.55 + 0.45 * ((real_t * 0.6 - ei as f64 * 0.5).sin() as f32)).max(0.2);
        let c = [lc[0] * lamp * scan, lc[1] * lamp * scan, lc[2] * lamp * scan];
        for (ddx, ddy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let (lx, ly) = local(hx + ex as f32 + ddx as f32, hy + ey as f32 + ddy as f32);
            ras.put(lx, ly, lin(c));
        }
    }
    // The maw and its mandibles.
    for dx in 8i32..=17 {
        for dy in -9i32..=-4 {
            let (lx, ly) = local(hx + dx as f32, hy + dy as f32 - open * 1.0);
            ras.put(lx, ly, lin(Metal::Dark.rgb(0.0)));
        }
        for t in 0..2 {
            let (lx, ly) = local(hx + dx as f32, hy - 3.0 + t as f32);
            ras.put(lx, ly, lin(Metal::Bone.lit(0.6, 1)));
            let (lx, ly) = local(hx + dx as f32 - 1.0, hy - 10.0 - open * 4.0 - t as f32);
            ras.put(lx, ly, lin(Metal::Bone.lit(0.6, -1)));
        }
    }
    quads += ras.flush(pos, col);
    let maw = to_world(hx + 17.0, hy - 6.0);
    // Lights: from inside the belly onto the ground and its own edges, in the
    // tier's colour; the stacks' fire.
    let lcol = tier_glow(a.tier, 0.35);
    let lcol = [lcol[0] * 255.0, lcol[1] * 255.0, lcol[2] * 255.0];
    if glow_lvl > 0.05 {
        for k in 0..5 {
            let x = 30.0 + 30.0 * k as f32;
            let (gx, gy) = to_world(x, BELLY_Y as f32);
            lights.push((gx, gy, 70.0, lcol, 0.25 + 0.45 * glow_lvl));
        }
    }
    // Smoke from the stacks, chuffing with the beat, now and then a black
    // belch; steam from the heart at fission.
    if a.burning {
        let belch = unit((now / 20.0).floor() as u64, a.id as u64) > 0.8 && (now / 20.0).fract() < 0.15;
        for &(sx, sy, mw) in &d.stacks {
            let (wx, wy) = to_world(sx, sy + 1.0);
            lights.push((wx, wy, 25.0 + mw as f64, [255.0, 150.0, 70.0], 0.4 + 0.4 * beat_v));
            puffs.smoke.push((wx, wy, -(f as f64) * 1.5, (0.4 + 0.9 * beat_v) * if belch { 3.0 } else { 1.0 }, if belch { 1.0 } else { 0.85 }, false));
        }
    }
    if a.tier == 1 {
        let (wx, wy) = to_world(d.heart.0, d.heart.1 + 4.0);
        puffs.smoke.push((wx, wy, 0.0, 0.6 + 0.6 * beat_v, 0.0, true));
    }
    if let Some((at, _)) = p.planted {
        puffs.dust.push((at.0, at.1, 12.0));
    }
    // Couriers: fuel down to its maw in jittered, winding lanes, milling a
    // moment before they go in; cells up from its hatch on a lane of their
    // own, glowing, with a spark trail.
    let hatch = to_world(d.hatch.0, d.hatch.1);
    let up_dir = (p.mid.0 / p.mid.0.hypot(p.mid.1).max(1.0), p.mid.1 / p.mid.0.hypot(p.mid.1).max(1.0));
    let side_dir = (-up_dir.1, up_dir.0);
    let mut n = 0;
    for (k, &(up, t0, t1, _el)) in a.trips.iter().enumerate() {
        if n > 160 {
            break;
        }
        let low = if up { hatch } else { maw };
        let lane = (if up { 1.0 } else { -1.0 }) * (14.0 + 10.0 * unit(k as u64, 3));
        let high = (up_dir.0 * a.mother_r + side_dir.0 * lane * 3.0, up_dir.1 * a.mother_r + side_dir.1 * lane * 3.0);
        for i in 0..6 {
            let lag = i as f64 * 0.045 + unit(k as u64 * 13 + i, 7) * 0.05;
            let mut s = ((now - t0) / (t1 - t0).max(1e-3) - lag).clamp(0.0, 1.0);
            if s <= 0.0 || s >= 1.0 {
                continue;
            }
            if !up {
                s = 1.0 - s;
            }
            let e = smooth(s);
            let (x, y) = (low.0 + (high.0 - low.0) * e, low.1 + (high.1 - low.1) * e);
            let jitter = 4.0 * unit(k as u64 * 7 + i, 9) - 2.0;
            let wind = (s * std::f64::consts::PI).sin() * (lane + jitter) * (now * 0.7 + k as f64 * 1.3 + i as f64 * 0.6).sin();
            let (mut wx, mut wy) = (x + side_dir.0 * wind, y + side_dir.1 * wind);
            if !up && s < 0.08 {
                // Milling at the maw before going in.
                let ang = now * 2.0 + i as f64 * 1.1;
                wx += ang.cos() * 4.0;
                wy += ang.sin() * 4.0;
            }
            let sp = to_screen(wx, wy);
            let dir = if up { (up_dir.0 as f32, up_dir.1 as f32) } else { (-up_dir.0 as f32, -up_dir.1 as f32) };
            crate::machines::draw_courier(scr, sp, (k * 7 + i as usize) as u32 ^ 0xACC, dir, lc, lamp, pos, col);
            let mut r2 = Raster::new(scr, sp, 0.0);
            if up {
                let c = lin([lc[0] * 1.4, lc[1] * 1.4, lc[2] * 1.4]);
                for (ux, uy) in [(0.0f32, -1.0f32), (1.0, -1.0), (0.0, -2.0), (1.0, -2.0), (0.0, -3.0), (1.0, -3.0)] {
                    r2.put(ux - 0.5, uy, c);
                }
                // (Its spark trail.)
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
        for i in 0..48 {
            let ang = now * 0.5 + i as f64 * 0.37;
            let rr = 70.0 + 30.0 * unit(i, 41);
            let (wx, wy) = (p.mid.0 + ang.cos() * rr, p.mid.1 + ang.sin() * rr * 0.5);
            crate::machines::draw_courier(scr, to_screen(wx, wy), i as u32 ^ 0xD20, (ang.cos() as f32, ang.sin() as f32), lc, lamp, pos, col);
        }
    }
    quads
}

/// An energy storage ship's picture size (m).
pub const SW: usize = 64;
pub const SH: usize = 26;

/// A painted ship: each cell's colour (sRGB, bottom row first; alpha 0 for
/// air), its cell nodules (cell indices, bottom first), its eyes.
pub struct Painted {
    pub px: Vec<[f32; 4]>,
    pub nodes: Vec<(usize, f32)>,
    pub eyes: Vec<usize>,
}

/// Paint an energy storage ship: a ribbed egg-shaped sac, darker as the
/// mass ships are, with clusters of cell nodules and a prow with eyes.
pub fn paint_ship(seed: u64) -> Painted {
    let (w, h) = (SW, SH);
    let mut px = vec![[0.0f32; 4]; w * h];
    let cx = 28.0f32;
    let cy = 12.0f32;
    let inside = |x: f32, y: f32| -> bool {
        // (An egg: fuller at the rear.)
        let u = (x - cx) / if x < cx { 27.0 } else { 24.0 };
        let v = (y - cy) / (11.0 - 2.0 * u.max(0.0));
        u * u + v * v <= 1.0
    };
    let dark = 0.55f32;
    let mut nodes = Vec::new();
    let mut eyes = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32, y as f32);
            if !inside(fx, fy) {
                continue;
            }
            let g = unit(seed ^ ((x as u64) << 8) ^ y as u64, 0xE5) as f32;
            let up = !inside(fx, fy + 1.0);
            let down = !inside(fx, fy - 1.0);
            let step = if up { 1 } else if down { -1 } else { 0 };
            let rib = ((fx + 3.0 * (fy - cy).abs() / 11.0 + seed as f32 % 5.0) % (6.0 + 3.0 * unit(seed, (x / 8) as u64) as f32)) < 1.0;
            let c = if rib { Metal::Bone.lit(g, step) } else { Metal::Sinew.lit(g, step) };
            px[y * w + x] = [c[0] * dark * 1.3, c[1] * dark * 1.3, c[2] * dark * 1.3, 1.0];
        }
    }
    // Cell nodules: clusters of 1x1 to 3x3 in the lower two thirds.
    for ci in 0..12u64 {
        let nx = 6.0 + 42.0 * unit(seed, 100 + ci) as f32;
        let ny = 4.0 + 10.0 * unit(seed, 200 + ci) as f32;
        let n = 2 + (4.0 * unit(seed, 300 + ci)) as i32;
        for k in 0..n {
            let s = 1 + (3.0 * unit(seed, 400 + ci * 9 + k as u64)) as i32;
            let ox = nx + (unit(seed, 500 + ci * 9 + k as u64) as f32 - 0.5) * 6.0;
            let oy = ny + (unit(seed, 600 + ci * 9 + k as u64) as f32 - 0.5) * 3.0;
            for dy in 0..s {
                for dx in 0..s {
                    let (x, y) = ((ox as i32 + dx) as usize, (oy as i32 + dy) as usize);
                    if x < w && y < h && inside(x as f32, y as f32 - 1.0) && px[y * w + x][3] > 0.0 {
                        let i = y * w + x;
                        px[i] = [0.06, 0.07, 0.07, 1.0];
                        nodes.push((i, y as f32));
                    }
                }
            }
        }
    }
    nodes.sort_by(|a, b| a.1.total_cmp(&b.1));
    nodes.dedup_by_key(|n| n.0);
    // The prow: a head at the front with an eye cluster.
    for x in 50..58usize {
        for y in 9..16usize {
            let u = (x as f32 - 50.0) / 8.0;
            if (y as f32 - 12.5).abs() > 3.5 * (1.0 - u * u).max(0.0) + 0.5 {
                continue;
            }
            let g = unit(seed ^ ((x as u64) << 8) ^ y as u64, 0xE6) as f32;
            let c = Metal::Armour.lit(g, 0);
            px[y * w + x] = [c[0] * dark, c[1] * dark, c[2] * dark, 1.0];
        }
    }
    for &(x, y) in &[(53usize, 13usize), (55, 12), (53, 11)] {
        eyes.push(y * w + x);
    }
    Painted { px, nodes, eyes }
}

/// Draw the energy storage ships in the mother swarm: `n` of them, the
/// reserve `reserve` of `ship_e` each, when each was built (game s; those it
/// arrived with have none), at game time `now`. `at(a)` is the swarm's
/// middle radius and half-thickness at angle a, `centre` its middle angle,
/// `alt` its radius.
#[allow(clippy::too_many_arguments)]
pub fn draw_ships(scr: &Screen, to_screen: &dyn Fn(f64, f64) -> Vec2, at: &dyn Fn(f64) -> (f64, f64), centre: f64, alt: f64, n: usize, built: &[f64], reserve: f64, ship_e: f64, now: f64, real_t: f64, lc: [f32; 3], lamp: f32, pos: &mut Vec<[f32; 3]>, col: &mut Vec<[f32; 4]>) -> usize {
    static PAINTED: std::sync::LazyLock<std::sync::Mutex<HashMap<usize, std::sync::Arc<Painted>>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    static SHOWN: std::sync::LazyLock<std::sync::Mutex<HashMap<usize, (f32, f64)>>> = std::sync::LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));
    let mut quads = 0;
    let first = n.saturating_sub(built.len());
    let spacing = 76.0 / alt.max(1.0);
    let mut ends: Vec<((f64, f64), (f64, f64))> = Vec::new();
    for k in 0..n.min(64) {
        let p = PAINTED.lock().unwrap().entry(k).or_insert_with(|| std::sync::Arc::new(paint_ship(dft_sim::noise::hash(k as u64, 3, 0, 0xE5E5)))).clone();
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
        let level = fill * SH as f32 * 0.75;
        let mut ras = Raster::new(scr, to_screen(c.0, c.1), ang);
        let grow_y = grown * (SH as f32 + 2.0);
        for y in 0..SH {
            for x in 0..SW {
                let i = y * SW + x;
                let px = p.px[i];
                if px[3] <= 0.0 {
                    continue;
                }
                if y as f32 > grow_y + 2.0 * unit(x as u64, k as u64) as f32 - 1.0 {
                    continue;
                }
                ras.put(x as f32 - SW as f32 / 2.0, y as f32 - SH as f32 / 2.0, lin([px[0], px[1], px[2]]));
            }
        }
        // Lit nodules: below the fill line, which wobbles a block.
        for &(i, ny) in &p.nodes {
            let x = i % SW;
            let wob = (real_t * 0.9 + x as f64 * 0.4 + k as f64).sin() as f32;
            if ny > level + wob || ny > grow_y {
                continue;
            }
            let dith = if unit(i as u64, k as u64 ^ 0x77) > 0.5 { 0.85 } else { 1.0 };
            let c = [lc[0] * lamp * dith, lc[1] * lamp * dith, lc[2] * lamp * dith];
            ras.put(x as f32 - SW as f32 / 2.0, (i / SW) as f32 - SH as f32 / 2.0, lin(c));
        }
        if grown >= 1.0 {
            for &i in &p.eyes {
                ras.put((i % SW) as f32 - SW as f32 / 2.0, (i / SW) as f32 - SH as f32 / 2.0, lin([lc[0] * lamp, lc[1] * lamp, lc[2] * lamp]));
            }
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
