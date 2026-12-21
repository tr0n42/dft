//! The shared parts library and materials, for every machine (the art director, 20 Dec 2026,
//! docs/art-direction/2026-12-20-ship-redesign/direction.md, choice 13; Benjamin, 17 Dec: "the
//! external parts need to have both a shared library and pieces that are unique to each reactor
//! type ... a good procedural generation engine that we can then take to other units"; 20 Dec:
//! appendages "mostly like the ones for other ships, drawing from that common library of parts").
//!
//! - **Materials** (choice 7): the named palettes RUST, STEEL, BRASS, VERDI, OIL, PRIMER and
//!   TEMPER, lit to grime, and the surface helpers of choice 9 (plates in staggered courses, per
//!   block grain). Benjamin, 20 Dec: grey flat panels "betray that Noita look we have been
//!   pursuing": every surface two materials and a history.
//! - **Parts**: the Accumulator's shared parts (acc_parts.rs `K`: PumpBulb, Vat, Globe, Valve,
//!   Gauges, Fins, Hatch, Ladder, Receiver; their shapes stay there for now) and the new shared
//!   ones drawn here (Clamp, Vent, Mast, Telltale, Cleat), each facing up or hanging down, as
//!   blocks classed by what they are (`Mat`) so the machine paints them in its own materials.
//!
//! The Accumulator still paints its parts itself; moving its materials and the part shapes here
//! is the next step (needs Benjamin: the palettes are game-wide).

use crate::acc_parts::K;

/// Rust, lit to grime (sRGB 0-1).
pub const RUST: [[f32; 3]; 4] = [c8(168, 86, 42), c8(140, 66, 34), c8(104, 48, 28), c8(70, 36, 24)];
/// Bare steel.
pub const STEEL: [[f32; 3]; 3] = [c8(176, 174, 166), c8(140, 138, 132), c8(104, 102, 98)];
pub const BRASS: [[f32; 3]; 4] = [c8(204, 164, 84), c8(160, 122, 58), c8(112, 84, 42), c8(72, 54, 32)];
/// Verdigris, on brass.
pub const VERDI: [[f32; 3]; 3] = [c8(110, 170, 146), c8(76, 126, 108), c8(50, 88, 76)];
pub const OIL: [[f32; 3]; 2] = [c8(30, 26, 28), c8(20, 18, 22)];
pub const OIL_SHEEN: [f32; 3] = c8(84, 70, 110);
/// Red-oxide primer: a new plate before its livery.
pub const PRIMER: [[f32; 3]; 4] = [c8(176, 84, 58), c8(150, 62, 42), c8(112, 46, 34), c8(74, 34, 28)];
/// Heat tint, nearest the heat first: straw, brown, purple, blue. (The shared library's: for
/// machines still to come.)
#[allow(dead_code)]
pub const TEMPER: [[f32; 3]; 4] = [c8(196, 170, 100), c8(166, 110, 60), c8(120, 70, 120), c8(64, 84, 150)];

const fn c8(r: u8, g: u8, b: u8) -> [f32; 3] {
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}

/// Step `k` of a palette, the last past its end.
pub fn step(p: &[[f32; 3]], k: usize) -> [f32; 3] {
    p[k.min(p.len() - 1)]
}

/// A colour times `k` (a livery's lit, main, shade and grime steps: 1.2, 1, 0.75, 0.5).
pub fn times(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|x| (x * k).min(1.0))
}

/// Mix `a` toward `b` by `t`. (The shared library's: for machines still to come.)
#[allow(dead_code)]
pub fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// A number in [0, 1) for a block and a salt (the same every frame).
pub fn hash(u: i32, w: i32, salt: u64) -> f32 {
    let h = dft_sim::noise::hash(salt, u as i64, w as i64, 0x9A27);
    dft_sim::noise::unit(h) as f32
}

/// A block's grain: its colour a few percent either way, by the block (choice 9: material in
/// every pixel, never one shade a panel).
pub fn grain(c: [f32; 3], u: i32, w: i32, salt: u64, amount: f32) -> [f32; 3] {
    let g = 1.0 + amount * (2.0 * hash(u, w, salt ^ 0x6A) - 1.0);
    let hue = 0.02 * (2.0 * hash(u, w, salt ^ 0x6B) - 1.0);
    [(c[0] * (g + hue)).min(1.0), (c[1] * g).min(1.0), (c[2] * (g - hue)).min(1.0)]
}

/// Where a block sits in plating of staggered courses, `pw` by `ph` blocks, rows counted from
/// `w0` (choice 9).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Plate {
    /// A seam between plates (at the grime step).
    Seam,
    /// A rivet on a seam (only drawn close in).
    Rivet,
    /// A plate's top row (a step lighter).
    Top,
    Face,
}

pub fn plate(u: i32, w: i32, w0: i32, pw: i32, ph: i32) -> Plate {
    let row = (w - w0).rem_euclid(ph);
    let course = (w - w0).div_euclid(ph);
    let off = if course.rem_euclid(2) == 1 { pw / 2 } else { 0 };
    let col = (u + off).rem_euclid(pw);
    if row == 0 {
        if u.rem_euclid(3) == 0 && col != 0 {
            Plate::Rivet
        } else {
            Plate::Seam
        }
    } else if col == 0 {
        Plate::Seam
    } else if row == ph - 1 {
        Plate::Top
    } else {
        Plate::Face
    }
}

/// What a part's block is, for the machine to paint in its own materials.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mat {
    /// Its body (steel, painted, rusting).
    Body,
    /// A bright fitting (brass).
    Bright,
    /// A dark recess, a throat.
    Dark,
    /// Lit by what it holds (the machine's medium).
    Glow,
    /// A telltale in the swarm's colour.
    Lamp,
    /// A mouth that opens (a receiver's).
    Mouth,
    /// A vent's flame.
    Flame,
}

/// A part from the library: the Accumulator's shared ones, or the new ones.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Lib(K),
    /// A folded grab arm of three pieces with a claw.
    Clamp,
    /// A thrust nozzle.
    Vent,
    /// A stepped, tapered mast with a lamp at its top.
    Mast,
    /// A lamp on a bracket. (This and the perch: the library's, for machines still to come.)
    #[allow(dead_code)]
    Telltale,
    /// A keeper's perch.
    #[allow(dead_code)]
    Cleat,
}

/// A part's blocks, `w` wide and `h` tall, standing up from (0, 0) along +y, or hanging down from
/// it along -y (`down`), x from 0 to w - 1.
pub fn blocks(part: Part, w: i32, h: i32, salt: u64, down: bool) -> Vec<(i32, i32, Mat)> {
    let mut out: Vec<(i32, i32, Mat)> = Vec::new();
    match part {
        Part::Lib(k) => {
            let raw = crate::acc_parts::still_blocks(k, w, h, salt, 3);
            let lum = |c: [f32; 3]| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
            let mut seen = std::collections::HashSet::new();
            for &(x, y, c) in &raw {
                let l = lum(c);
                let m = if l < 0.12 {
                    Mat::Dark
                } else if l > 0.42 {
                    Mat::Bright
                } else {
                    Mat::Body
                };
                seen.insert((x, y));
                out.push((x, y, m));
            }
            // What the Accumulator draws live, as glow or a mouth here.
            let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
            for y in 0..h {
                for x in 0..w {
                    if seen.contains(&(x, y)) {
                        continue;
                    }
                    let inside = match k {
                        K::PumpBulb | K::Globe => {
                            (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) < w as f32 / 2.0 - 1.2
                        }
                        K::Vat => x > 0 && x < w - 1 && y > 0 && y < h - 1,
                        K::Hatch => (x == 1 || x == 2) && y == 1,
                        K::Gauges => y == 2 && x % 4 == 0,
                        // (The stem whole, so the fins hang on it: the art critic, 21 Dec.)
                        K::Fins => x == 0,
                        _ => false,
                    };
                    if inside {
                        out.push((x, y, if k == K::Gauges { Mat::Lamp } else { Mat::Glow }));
                    }
                }
            }
            if k == K::Receiver {
                // Its throat's last rows are the mouth (the belly valve).
                for e in out.iter_mut() {
                    if e.2 == Mat::Dark && e.1 >= h - 3 {
                        e.2 = Mat::Mouth;
                    }
                }
            }
        }
        Part::Clamp => {
            // Three pieces folded: an upper arm back, a forearm forward, a claw of two tines.
            let a = (h * 2 / 5).max(3);
            for y in 0..a {
                for x in 0..2 {
                    out.push((x + y / 3, y, Mat::Body));
                }
            }
            let (ex, ey) = (a / 3, a);
            out.push((ex, ey, Mat::Bright));
            out.push((ex + 1, ey, Mat::Bright));
            for i in 0..(w - 1).max(2) {
                let y = ey + 1 + i * (h - a - 3).max(1) / (w - 1).max(2);
                out.push((ex + 1 + i, y, Mat::Body));
                out.push((ex + 1 + i, y + 1, Mat::Body));
            }
            let (cx, cy) = (ex + w - 1, (ey + (h - a)).min(h - 2));
            out.push((cx, cy, Mat::Bright));
            for t in 0..2 {
                out.push((cx + 1, cy + t, Mat::Body));
                out.push((cx - 1, cy + 1 + t, Mat::Body));
            }
            out.push((cx + 1, cy + 2, Mat::Dark));
        }
        Part::Vent => {
            // A bell widening to its mouth, the flame in it.
            for y in 0..h {
                let half = 1 + (y * (w / 2 - 1).max(0)) / h.max(1);
                let cx = w / 2;
                for x in cx - half..cx + half {
                    let edge = x == cx - half || x == cx + half - 1;
                    out.push((x, y, if edge { Mat::Body } else if y == h - 1 { Mat::Flame } else { Mat::Dark }));
                }
            }
        }
        Part::Mast => {
            // Stepped and tapered: 3 wide, then 2, then 1, a lamp at its top.
            for y in 0..h {
                let wide = if y < h / 3 { 3 } else if y < 2 * h / 3 { 2 } else { 1 };
                for x in 0..wide {
                    out.push((x, y, if y % 5 == 4 { Mat::Bright } else { Mat::Body }));
                }
            }
            out.push((0, h, Mat::Lamp));
        }
        Part::Telltale => {
            for y in 0..h.max(2) - 1 {
                out.push((0, y, Mat::Body));
            }
            out.push((1, h.max(2) - 2, Mat::Body));
            out.push((1, h.max(2) - 1, Mat::Lamp));
        }
        Part::Cleat => {
            for x in 0..w.max(3) {
                out.push((x, 0, Mat::Body));
            }
            out.push((0, 1, Mat::Bright));
            out.push((w.max(3) - 1, 1, Mat::Bright));
        }
    }
    if down {
        for e in out.iter_mut() {
            e.1 = -1 - e.1;
        }
    }
    out
}
