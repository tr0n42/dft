//! The sky: a galaxy generated from a seed, and the view of it from where the swarm is (Benjamin,
//! 22 Dec 2026: "generate a random galaxy and then establish a position within so we can move
//! logically within it along with nebulae and other macro-stellar phenomena that can be seen from
//! many light years away ... we don't need accuracy per se, but I'd like the background to be as
//! interesting as the foreground with some adherence to reality").
//!
//! The galaxy: a disc of stars falling off exponentially from its middle (scale length ~3 kpc,
//! thin, ~0.3 kpc), a bulge, logarithmic spiral arms where young blue stars and dust gather (the
//! arms a density wave the stars pass through), dust in a thinner layer riding the arms' inner
//! edges. The swarm sits at a point in the disc (each body its own: `Spot`). Each direction of the
//! sky is a line of sight marched out through the disc from there: the stars' light summed, the
//! dust's absorption taken off on the way. So the band of the galaxy, its bright bulge one way,
//! its dark lanes and its thin far side all come out of the model, not painted on. Over it:
//! stars in their spectral colours (bright ones as few as they are), nebulae in the arms near us
//! (emission red, reflection blue, dark clouds, planetary shells, supernova remnants), globular
//! clusters gathered toward the core, a few galaxies far off the band.
//!
//! Drawn in the game's look: stepped levels (no smooth gradients) and an ordered dither, two
//! screen pixels a texel. The panorama is longitude by latitude in the view's own frame (the band
//! tilted across it); stars.rs shows a window of it with a gentle parallax.
use dft_sim::noise::{fbm, hash, unit};

/// The panorama's size in texels (360 by 180 degrees).
pub const W: usize = 1920;
pub const H: usize = 960;
/// The diffuse light is worked out on a coarser grid, then filled in (it is smooth anyway).
const COARSE: usize = 4;

#[derive(Clone, Copy, Debug)]
pub struct Galaxy {
    #[allow(dead_code)]
    pub seed: u64,
    pub arms: u32,
    /// Arm pitch (radians), disc scale length and height (kpc), dust height, bulge radius.
    pub pitch: f64,
    pub rd: f64,
    pub h: f64,
    pub hd: f64,
    pub rb: f64,
    pub radius: f64,
    pub arm_w: f64,
    pub phase: f64,
}

impl Galaxy {
    pub fn new(seed: u64) -> Galaxy {
        let u = |k: i64| unit(hash(seed, k, 0, 0x6A1A));
        Galaxy {
            seed,
            arms: if u(1) < 0.6 { 2 } else { 4 },
            pitch: (10.0 + 10.0 * u(2)).to_radians(),
            rd: 2.6 + 0.9 * u(3),
            h: 0.25 + 0.1 * u(4),
            hd: 0.05 + 0.03 * u(5),
            rb: 0.9 + 0.6 * u(6),
            radius: 15.0 + 4.0 * u(7),
            arm_w: 0.35 + 0.2 * u(8),
            phase: std::f64::consts::TAU * u(9),
        }
    }

    /// How much of an arm is at (x, y) (0..1), and of its dust lane (just inside it).
    pub fn arm(&self, x: f64, y: f64) -> (f64, f64) {
        let r = (x * x + y * y).sqrt().max(0.05);
        let th = y.atan2(x);
        let per = std::f64::consts::TAU / self.arms as f64;
        let spiral = (r / 1.0).ln() / self.pitch.tan();
        let wrap = |a: f64| (a.rem_euclid(per) + per * 0.5).rem_euclid(per) - per * 0.5;
        let d = wrap(th - spiral - self.phase) * r;
        let dd = wrap(th - spiral - self.phase + 0.12) * r;
        let w = self.arm_w * (0.6 + 0.4 * (r / 8.0).min(1.5));
        let inner = ((r - 2.0) / 1.5).clamp(0.0, 1.0);
        ((-(d * d) / (2.0 * w * w)).exp() * inner, (-(dd * dd) / (2.0 * 0.5 * w * 0.5 * w)).exp() * inner)
    }

    /// Light from old stars and young ones, and dust, per kpc at a point.
    pub fn at(&self, p: [f64; 3]) -> (f64, f64, f64) {
        let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let z = p[2];
        if r > self.radius * 1.3 {
            return (0.0, 0.0, 0.0);
        }
        let edge = (1.0 - ((r - self.radius) / (0.3 * self.radius)).max(0.0)).clamp(0.0, 1.0);
        let disc = (-r / self.rd).exp() * edge;
        let sech = 1.0 / (z / self.h).cosh();
        let (a, ad) = self.arm(p[0], p[1]);
        let rr = (r * r + (z * 3.0) * (z * 3.0)).sqrt();
        let bulge = 6.0 * (-(rr / self.rb).powf(1.3)).exp();
        let old = disc * sech * sech * (0.7 + 0.5 * a) + bulge;
        let young = disc * (1.0 / (z / (0.4 * self.h)).cosh()).powi(2) * a * 1.6;
        let dust = (-r / (self.rd * 1.3)).exp() * (-(z.abs()) / self.hd).exp() * (0.35 + 3.0 * ad) * edge;
        (old, young, dust)
    }
}

/// The campaign's home in the galaxy (its playthrough seed; 0: none, each body placed by its own).
/// A thing in the galaxy big enough to see from far off: where it is (kpc, the galaxy's frame),
/// how big (kpc across, its radius), what kind, and its own seed. One list for the whole galaxy, so
/// the sky (from wherever the swarm is) and the Gateway's map show the same nebulae and clusters
/// (Benjamin, 23 Dec: "add some nebular and other macro-level stuff to the galaxy. adapt the
/// actual background galaxy in game to work with the one you've generated").
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Glowing hydrogen where stars are born (H-alpha red), in the arms.
    Emission,
    /// Dust lit blue by young stars, in the arms.
    Reflection,
    /// Dust thick enough to blot out what is behind it, in the arms.
    Dark,
    /// A dying star's shell (teal), anywhere.
    Planetary,
    /// A supernova's remnant (filaments), anywhere.
    Remnant,
    /// A giant star-forming complex: a knot of emission and young stars along an arm, seen from
    /// across the galaxy.
    Complex,
    /// A young open cluster, in the arms.
    Open,
    /// An old globular cluster, in the halo round the core.
    Globular,
    /// A dwarf galaxy circling this one.
    Dwarf,
}

#[derive(Clone, Copy, Debug)]
pub struct Feature {
    pub kind: Kind,
    pub pos: [f64; 3],
    pub size: f64,
    pub seed: u64,
    pub bright: f64,
}

impl Galaxy {
    /// Every feature of the galaxy, from its seed (the same list every call).
    pub fn features(&self) -> Vec<Feature> {
        let s = self.seed ^ 0xFEA7;
        let u = |a: i64, b: i64| unit(hash(s, a, b, 0xFE));
        let mut out = Vec::new();
        // Nebulae: those of star birth only in the arms, the rest anywhere in the disc.
        let mut k = 0i64;
        let mut n = 0;
        while n < 700 && k < 40_000 {
            k += 1;
            let r = self.radius * 0.95 * u(k, 1).sqrt().max(0.06);
            let a = std::f64::consts::TAU * u(k, 2);
            let p = [r * a.cos(), r * a.sin(), (u(k, 3) + u(k, 4) - 1.0) * 0.08];
            let (arm, _) = self.arm(p[0], p[1]);
            let kind_u = u(k, 5);
            let kind = if kind_u < 0.38 {
                Kind::Emission
            } else if kind_u < 0.55 {
                Kind::Reflection
            } else if kind_u < 0.7 {
                Kind::Dark
            } else if kind_u < 0.85 {
                Kind::Planetary
            } else {
                Kind::Remnant
            };
            if matches!(kind, Kind::Emission | Kind::Reflection | Kind::Dark) && u(k, 6) > arm {
                continue;
            }
            // (Fewer far out, as the disc thins.)
            if u(k, 7) > (-r / (self.rd * 1.6)).exp() * 2.0 {
                continue;
            }
            let size = match kind {
                Kind::Emission => 0.03 + 0.08 * u(k, 8),
                Kind::Reflection => 0.01 + 0.025 * u(k, 8),
                Kind::Dark => 0.02 + 0.06 * u(k, 8),
                Kind::Planetary => 0.0008 + 0.0015 * u(k, 8),
                _ => 0.01 + 0.03 * u(k, 8),
            };
            out.push(Feature { kind, pos: p, size, seed: hash(s, k, 9, 0xFF), bright: 0.45 + 0.55 * u(k, 10) });
            n += 1;
        }
        // Giant complexes strung along the arms.
        let mut n = 0;
        while n < 40 && k < 80_000 {
            k += 1;
            let r = self.radius * (0.15 + 0.75 * u(k, 1));
            let a = std::f64::consts::TAU * u(k, 2);
            let p = [r * a.cos(), r * a.sin(), (u(k, 3) - 0.5) * 0.05];
            if self.arm(p[0], p[1]).0 < 0.6 {
                continue;
            }
            out.push(Feature { kind: Kind::Complex, pos: p, size: 0.15 + 0.3 * u(k, 8), seed: hash(s, k, 9, 0xFF), bright: 0.6 + 0.4 * u(k, 10) });
            n += 1;
        }
        // Open clusters, in the arms.
        let mut n = 0;
        while n < 300 && k < 160_000 {
            k += 1;
            let r = self.radius * 0.9 * u(k, 1).sqrt();
            let a = std::f64::consts::TAU * u(k, 2);
            let p = [r * a.cos(), r * a.sin(), (u(k, 3) - 0.5) * 0.06];
            if u(k, 6) > self.arm(p[0], p[1]).0 {
                continue;
            }
            out.push(Feature { kind: Kind::Open, pos: p, size: 0.003 + 0.008 * u(k, 8), seed: hash(s, k, 9, 0xFF), bright: 0.5 + 0.5 * u(k, 10) });
            n += 1;
        }
        // Globular clusters: a round halo, gathered toward the core.
        for g in 0..150i64 {
            let r = -3.5 * (1.0 - u(g, 21)).ln() + 0.5;
            let (ct, ph) = (2.0 * u(g, 22) - 1.0, std::f64::consts::TAU * u(g, 23));
            let st = (1.0 - ct * ct).sqrt();
            out.push(Feature { kind: Kind::Globular, pos: [r * st * ph.cos(), r * st * ph.sin(), r * ct], size: 0.02 + 0.03 * u(g, 24), seed: hash(s, g, 25, 0xFF), bright: 0.5 + 0.5 * u(g, 26) });
        }
        // Dwarf galaxies circling it.
        for d in 0..3i64 {
            let r = 25.0 + 40.0 * u(d, 31);
            let (ct, ph) = (2.0 * u(d, 32) - 1.0, std::f64::consts::TAU * u(d, 33));
            let st = (1.0 - ct * ct).sqrt();
            out.push(Feature { kind: Kind::Dwarf, pos: [r * st * ph.cos(), r * st * ph.sin(), r * ct * 0.7], size: 1.0 + 2.0 * u(d, 34), seed: hash(s, d, 35, 0xFF), bright: 0.6 + 0.4 * u(d, 36) });
        }
        out
    }
}

/// The Hubble palette (sulphur red, hydrogen green, oxygen blue), as the space telescope's false
/// colour pictures show nebulae (Benjamin, 23 Dec: "Apply the Hubble color shift to everything to
/// give it that pretty false color look, despite it not being realistic"): `t` 0 is a cloud's hot
/// core (oxygen: blue, teal), the middle its hydrogen (gold), 1 its edge (sulphur: orange, rust).
pub fn hubble(t: f64) -> [f64; 3] {
    const STOPS: [(f64, [f64; 3]); 5] = [(0.0, [0.3, 0.6, 1.0]), (0.28, [0.32, 0.88, 0.85]), (0.55, [0.98, 0.86, 0.42]), (0.8, [1.0, 0.56, 0.22]), (1.0, [0.78, 0.28, 0.16])];
    let t = t.clamp(0.0, 1.0);
    for w in STOPS.windows(2) {
        let ((t0, a), (t1, b)) = (w[0], w[1]);
        if t <= t1 {
            let k = (t - t0) / (t1 - t0);
            return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
        }
    }
    STOPS[4].1
}

pub static HOME: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Where the swarm is in the galaxy, and how the sky's frame is turned (each body its own).
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub pos: [f64; 3],
    /// The view's frame in the galaxy's: its x (longitude 0), y and z (latitude 90) axes.
    pub frame: [[f64; 3]; 3],
}

impl Spot {
    pub fn for_body(g: &Galaxy, body_seed: u64) -> Spot {
        let u = |k: i64| unit(hash(body_seed, k, 1, 0x5B07));
        // (Where in the galaxy: the playthrough's home when there is one (`HOME`), every body of a
        // campaign within a light-year of it, so they share one sky (the accuracy critic, 23 Dec:
        // "The sky moves 30,000 LY for a 0.3 LY trip"); only the view's frame is the body's own.)
        let home = HOME.load(std::sync::atomic::Ordering::Relaxed);
        let at = if home != 0 { home } else { body_seed };
        let p = |k: i64| unit(hash(at, k, 1, 0x5B07));
        let r0 = 5.5 + 5.0 * p(1);
        let a0 = std::f64::consts::TAU * p(2);
        let pos = [r0 * a0.cos(), r0 * a0.sin(), (p(3) - 0.5) * 0.04];
        let _ = (g, u);
        Spot::at(pos, body_seed)
    }

    /// The view from `pos` (kpc, the galaxy's frame), its frame turned by `view_seed` (the galaxy
    /// viewer puts the eye anywhere).
    pub fn at(pos: [f64; 3], view_seed: u64) -> Spot {
        let u = |k: i64| unit(hash(view_seed, k, 1, 0x5B07));
        // The view's pole near the galaxy's (tipped up to 8 degrees, turned about it by the seed),
        // so the band runs along the panorama's middle with a gentle wave, and turning the sky
        // about its pole carries the view along the disc (Benjamin, 29 Dec: "slowly rotate the
        // galaxy background as the run progresses ... make the axis of rotation have some
        // randomness but generally follow the galactic disc"; tipped 50-70 degrees till then).
        let tilt = (8.0 * u(4)).to_radians();
        let spin = std::f64::consts::TAU * u(5);
        let zv = [tilt.sin() * spin.cos(), tilt.sin() * spin.sin(), tilt.cos()];
        let any = if zv[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] };
        let xv = norm(cross(any, zv));
        let yv = cross(zv, xv);
        Spot { pos, frame: [xv, yv, zv] }
    }

    /// The galaxy-frame direction of panorama texel (i, j).
    pub fn dir(&self, i: f64, j: f64) -> [f64; 3] {
        let lon = (i / W as f64) * std::f64::consts::TAU;
        let lat = (0.5 - j / H as f64) * std::f64::consts::PI;
        let (cl, sl) = (lat.cos(), lat.sin());
        let v = [cl * lon.cos(), cl * lon.sin(), sl];
        let f = &self.frame;
        [f[0][0] * v[0] + f[1][0] * v[1] + f[2][0] * v[2], f[0][1] * v[0] + f[1][1] * v[1] + f[2][1] * v[2], f[0][2] * v[0] + f[1][2] * v[1] + f[2][2] * v[2]]
    }

    /// Where a galaxy-frame direction falls on the panorama (texels).
    pub fn texel(&self, d: [f64; 3]) -> (f64, f64) {
        let f = &self.frame;
        let v = [dot(f[0], d), dot(f[1], d), dot(f[2], d)];
        let lon = v[1].atan2(v[0]).rem_euclid(std::f64::consts::TAU);
        let lat = v[2].clamp(-1.0, 1.0).asin();
        (lon / std::f64::consts::TAU * W as f64, (0.5 - lat / std::f64::consts::PI) * H as f64)
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn norm(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt().max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// A line of sight from the spot: old light, young light, and what the dust lets through, out to
/// `far` kpc (log-spaced steps: near detail, far reach).
fn march(g: &Galaxy, from: [f64; 3], d: [f64; 3], far: f64) -> (f64, f64, f64) {
    let (mut old, mut young, mut t) = (0.0, 0.0, 1.0);
    let mut s = 0.02;
    while s < far {
        let ds = s * 0.12;
        let p = [from[0] + d[0] * s, from[1] + d[1] * s, from[2] + d[2] * s];
        let (o, y, dust) = g.at(p);
        old += o * t * ds;
        young += y * t * ds;
        t *= (-dust * 4.5 * ds).exp();
        if t < 0.003 {
            break;
        }
        s += ds;
    }
    (old, young, t)
}

/// The whole sky a little under the foreground, so the body and the swarm stand in front of it
/// (Benjamin, 29 Dec: "adjust the brightness based on distance with the background. it all look
/// like it's uniform").
const SKY_DIM: f64 = 0.8;

/// Stepped, dithered: a colour (linear 0..) to 8-bit, each channel on `levels` steps with a 4x4
/// ordered dither (the game's stepped look; no smooth gradients).
///
/// Benjamin, 29 Dec: "remove some of the heavy dithering on the background. it's a bit too
/// pixellated": more steps (16, from 7) and the dither at a third of its strength, about the
/// nearest step, so it only breaks up the bands instead of drawing a checkerboard over the sky.
const DITHER: f64 = 0.35;
fn stepped(c: [f64; 3], x: usize, y: usize, levels: f64) -> [u8; 3] {
    const BAYER: [[f64; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
    let th = (BAYER[y % 4][x % 4] + 0.5) / 16.0;
    // (In perceived brightness, so the dark end has its share of the steps: stepped in linear
    // light, the faintest step was a grid of dots over empty space.)
    let q = |v: f64| -> u8 {
        let v = v.clamp(0.0, 1.0).powf(1.0 / 2.2) * levels;
        let k = (v + (th - 0.5) * DITHER).round().max(0.0);
        ((k / levels).min(1.0).powf(2.2) * 255.0) as u8
    };
    [q(c[0]), q(c[1]), q(c[2])]
}

/// The most interesting place on a panorama (texels: its middle): where, within 35 degrees of
/// the middle row (the band), light, colour and contrast are richest, a few degrees round (the
/// sky's start in a run: Benjamin, 29 Dec, "Start the background's POV at the most interesting
/// part of it based on where we are").
pub fn interesting(px: &[u8]) -> (f64, f64) {
    const C: usize = 16;
    let (cw, ch) = (W / C, H / C);
    let mut score = vec![0.0f64; cw * ch];
    for cj in 0..ch {
        for ci in 0..cw {
            let (mut sl, mut sl2, mut sat) = (0.0, 0.0, 0.0);
            for j in (cj * C..(cj + 1) * C).step_by(2) {
                for i in (ci * C..(ci + 1) * C).step_by(2) {
                    let k = (j * W + i) * 4;
                    let (r, g, b) = (px[k] as f64, px[k + 1] as f64, px[k + 2] as f64);
                    let l = (r + g + b) / 765.0;
                    sl += l;
                    sl2 += l * l;
                    sat += (r.max(g).max(b) - r.min(g).min(b)) / 255.0;
                }
            }
            let n = (C * C / 4) as f64;
            let mean = sl / n;
            let sd = (sl2 / n - mean * mean).max(0.0).sqrt();
            score[cj * cw + ci] = mean + 2.0 * sat / n + 3.0 * sd;
        }
    }
    let lat_ok = |cj: usize| ((cj as f64 + 0.5) / ch as f64 - 0.5).abs() * 180.0 < 35.0;
    let mut best = (f64::MIN, W as f64 / 2.0, H as f64 / 2.0);
    for cj in 0..ch {
        if !lat_ok(cj) {
            continue;
        }
        for ci in 0..cw {
            // (A few cells round: a place, not one bright speck.)
            let mut s = 0.0;
            for dj in -2i64..=2 {
                for di in -3i64..=3 {
                    let j = (cj as i64 + dj).clamp(0, ch as i64 - 1) as usize;
                    let i = (ci as i64 + di).rem_euclid(cw as i64) as usize;
                    s += score[j * cw + i];
                }
            }
            if s > best.0 {
                best = (s, (ci as f64 + 0.5) * C as f64, (cj as f64 + 0.5) * C as f64);
            }
        }
    }
    (best.1, best.2)
}

/// The sky for a body: the panorama's RGBA, W by H, made on the calling thread (a second or so:
/// start it on another). `band` scales the galaxy's diffuse light (the band, its bulge and star
/// clouds; not the stars or nebulae): 1 as seen from home, less in a run, where ships cross it.
pub fn sky(galaxy_seed: u64, body_seed: u64, band: f64) -> Vec<u8> {
    let g = Galaxy::new(galaxy_seed);
    let spot = Spot::for_body(&g, body_seed);
    sky_at(&g, &spot, galaxy_seed ^ body_seed.rotate_left(17), band)
}

/// The sky from `spot` in galaxy `g`, `s` seeding its stars and far galaxies.
pub fn sky_at(g: &Galaxy, spot: &Spot, s: u64, band: f64) -> Vec<u8> {
    let (g, spot) = (*g, *spot);
    let (cw, ch) = (W / COARSE, H / COARSE);
    // The diffuse light, coarse, in threads.
    let mut coarse = vec![(0.0f64, 0.0f64, 1.0f64); cw * ch];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
    std::thread::scope(|sc| {
        for (k, chunk) in coarse.chunks_mut(cw * ch.div_ceil(threads)).enumerate() {
            let spot = &spot;
            let g = &g;
            sc.spawn(move || {
                let row0 = k * ch.div_ceil(threads);
                for (n, c) in chunk.iter_mut().enumerate() {
                    let (i, j) = (n % cw, row0 + n / cw);
                    let d = spot.dir((i as f64 + 0.5) * COARSE as f64, (j as f64 + 0.5) * COARSE as f64);
                    *c = march(g, spot.pos, d, 40.0);
                }
            });
        }
    });
    // Exposure: the band's brightest parts near full.
    let mut lum: Vec<f64> = coarse.iter().map(|c| c.0 + c.1).collect();
    lum.sort_by(|a, b| a.total_cmp(b));
    let top = lum[(lum.len() as f64 * 0.995) as usize].max(1e-9);
    let mut px = vec![0u8; W * H * 4];
    let mut img = vec![[0.0f64; 3]; W * H];
    let sample = |x: f64, y: f64| -> (f64, f64) {
        let (fx, fy) = (x / COARSE as f64 - 0.5, (y / COARSE as f64 - 0.5).clamp(0.0, ch as f64 - 1.0));
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let at = |i: f64, j: f64| {
            let i = (i as i64).rem_euclid(cw as i64) as usize;
            let j = (j.max(0.0) as usize).min(ch - 1);
            coarse[j * cw + i]
        };
        let (a, b, c, d) = (at(x0, y0), at(x0 + 1.0, y0), at(x0, y0 + 1.0), at(x0 + 1.0, y0 + 1.0));
        let o = (a.0 * (1.0 - tx) + b.0 * tx) * (1.0 - ty) + (c.0 * (1.0 - tx) + d.0 * tx) * ty;
        let yy = (a.1 * (1.0 - tx) + b.1 * tx) * (1.0 - ty) + (c.1 * (1.0 - tx) + d.1 * tx) * ty;
        (o, yy)
    };
    for j in 0..H {
        for i in 0..W {
            let (o, y) = sample(i as f64, j as f64);
            // Star clouds: the band mottled, as it is seen (clumps of stars, threads of dust).
            let m = 0.35 + 1.3 * fbm(s, i as f64 / 20.0, j as f64 / 20.0, 5);
            // (A soft curve, so the bulge keeps its shape instead of burning white.)
            let tone = |v: f64| 1.0 - (-1.8 * v).exp();
            let (o, y) = (tone(o / top * m) * band, tone(y / top * m) * 0.8 * band);
            // (In the Hubble palette's light: the old stars gold, the young teal.)
            let old = [1.0, 0.8, 0.5];
            let young = [0.4, 0.84, 0.95];
            let k = 0.85;
            img[j * W + i] = [k * (o * old[0] + y * young[0]), k * (o * old[1] + y * young[1]), k * (o * old[2] + y * young[2]) + 0.0015];
        }
    }
    // Deep-sky objects: the galaxy's own (`Galaxy::features`, shared with the Gateway's map), those
    // near enough to show, seen through the dust between. Each kind its own shape, after the
    // pictures the space telescopes made of real ones, in the Hubble palette (Benjamin, 29 Dec:
    // "add more variation to the nebulae and large objects in the galaxy. everything kinda looks
    // like polka dots on the galatcis band. use some real qorld imagery to get the right vibe but
    // in hubble false color for DSOs"): emission clouds lobed and torn, with dark pillars rimmed
    // in light (the Eagle's pillars, Carina, the Lagoon); dust as lanes and threads (the Pipe, the
    // Horsehead); remnants as broken filament shells (the Veil, the Crab); planetaries as rings,
    // hourglasses and nested shells (the Helix, the Butterfly, the Cat's Eye), mostly too small to
    // be more than a coloured star; globular clusters as tiny knots of stars; dwarf galaxies as
    // ragged clouds with pink knots (the Magellanic Clouds); galaxies far off the band as spirals,
    // edge-on discs with a dust lane, and ellipticals (Andromeda, the Sombrero, M87).
    let feats = g.features();
    let gal_z = [0.0, 0.0, 1.0];
    for f in feats.iter().filter(|f| matches!(f.kind, Kind::Emission | Kind::Reflection | Kind::Dark | Kind::Planetary | Kind::Remnant | Kind::Complex)) {
        let v = [f.pos[0] - spot.pos[0], f.pos[1] - spot.pos[1], f.pos[2] - spot.pos[2]];
        let dist = dot(v, v).sqrt();
        if dist < 1e-6 {
            continue;
        }
        let d = norm(v);
        let ang = (f.size / dist).atan();
        let rad = ang / std::f64::consts::PI * H as f64 * 1.6;
        let (cx, cy) = spot.texel(d);
        // (Along the band here, on the panorama: clouds in the disc lie along it.)
        let tdir = norm(cross(gal_z, d));
        let (bx, by) = spot.texel(norm([d[0] + tdir[0] * 0.01, d[1] + tdir[1] * 0.01, d[2] + tdir[2] * 0.01]));
        let band_axis = { let (mut dx, dy) = (bx - cx, by - cy); if dx > W as f64 / 2.0 { dx -= W as f64 } else if dx < -(W as f64) / 2.0 { dx += W as f64 } dy.atan2(dx) };
        let (_, _, t) = march(&g, spot.pos, d, dist);
        // (Fainter the farther: the near ones bright, the far ones a ghost.)
        let near = (0.6 / dist).sqrt().clamp(0.3, 1.0);
        let bright = (t.powf(0.4) * f.bright * near).min(1.0);
        dso(&mut img, f.kind, f.seed, (cx, cy), rad, band_axis, bright, dist);
    }
    // Globular clusters: the galaxy's own, old and round in the halo round the core, as they look
    // from tens of thousands of light-years: a knot of a few texels, its brightest stars picked out
    // round it (Omega Centauri, M13), never a soft disc.
    for f in feats.iter().filter(|f| f.kind == Kind::Globular) {
        let h = f.seed;
        let v = [f.pos[0] - spot.pos[0], f.pos[1] - spot.pos[1], f.pos[2] - spot.pos[2]];
        let dist = dot(v, v).sqrt().max(1e-3);
        let b = f.bright * (6.0 / dist).min(1.0);
        if b < 0.35 {
            continue;
        }
        let (cx, cy) = spot.texel(norm(v));
        let rad = ((f.size / dist).atan() / std::f64::consts::PI * H as f64 * 2.0).clamp(0.6, 3.5);
        let n = (rad * 2.0).ceil() as i64;
        for dy in -n..=n {
            for dx in -n..=n {
                let rr = ((dx * dx + dy * dy) as f64).sqrt() / rad;
                let core = (1.0 - rr).max(0.0).powf(2.0) * 0.7;
                let resolved = if unit(hash(h, dx, dy, 5)) < 0.22 * (2.0 - rr).max(0.0) { 0.35 } else { 0.0 };
                let a = (core + resolved) * b;
                if a <= 0.0 {
                    continue;
                }
                add_px(&mut img, cx + dx as f64, cy + dy as f64, [1.0 * a, 0.88 * a, 0.66 * a]);
            }
        }
    }
    // Dwarf galaxies circling it: ragged clouds, a bar of old stars, pink knots of star birth.
    for f in feats.iter().filter(|f| f.kind == Kind::Dwarf) {
        let v = [f.pos[0] - spot.pos[0], f.pos[1] - spot.pos[1], f.pos[2] - spot.pos[2]];
        let dist = dot(v, v).sqrt().max(1.0);
        let (cx, cy) = spot.texel(norm(v));
        let rad = ((f.size / dist).atan() / std::f64::consts::PI * H as f64).clamp(4.0, 60.0);
        let h = f.seed;
        let rot = std::f64::consts::PI * unit(hash(h, 1, 0, 0));
        let n = (rad * 1.5) as i64;
        for dy in -n..=n {
            for dx in -n..=n {
                let (u, w) = rot2(dx as f64, dy as f64, rot);
                let (wu, ww) = warp(h, u / rad, w / rad, 0.5);
                let e = (wu * wu / 1.0 + ww * ww / 0.45).sqrt();
                let nz = fbm(h, wu * 3.0, ww * 3.0, 5);
                let cloud = ((1.0 - e) * 1.3 + (nz - 0.5) * 1.6).clamp(0.0, 1.0);
                let bar = (-(ww / 0.12).powi(2)).exp() * (1.0 - (wu.abs() / 0.6).min(1.0)) * 0.6;
                let a = (cloud * 0.3 + bar * 0.3) * f.bright;
                let knot = ((fbm(h ^ 0x51, wu * 9.0, ww * 9.0, 3) - 0.72) * 6.0).clamp(0.0, 1.0) * cloud;
                add_px(&mut img, cx + dx as f64, cy + dy as f64, [0.8 * a + 0.9 * knot * 0.5, 0.82 * a + 0.3 * knot * 0.5, 0.95 * a + 0.55 * knot * 0.5]);
            }
        }
    }
    // Galaxies far off the band: mostly specks and small smudges, a few big enough to show their
    // kind: a spiral seen face-on, a disc edge-on with its dust lane, an elliptical's glow.
    for k in 0..14 {
        let h = hash(s, k, 9, 0x6A);
        let mut d = norm([unit(hash(h, 1, 0, 0)) - 0.5, unit(hash(h, 2, 0, 0)) - 0.5, unit(hash(h, 3, 0, 0)) - 0.5]);
        if d[2].abs() < 0.35 {
            d[2] = 0.35_f64.copysign(d[2] + 1e-9) + d[2];
            d = norm(d);
        }
        let (cx, cy) = spot.texel(d);
        let size = match k {
            0 => 26.0,
            1 => 14.0,
            2 => 9.0,
            _ => 1.5 + 4.0 * unit(hash(h, 4, 0, 0)).powf(2.0),
        };
        let kind = (unit(hash(h, 7, 0, 0)) * 3.0) as u32;
        galaxy_far(&mut img, h, (cx, cy), size, kind);
    }
    // Stars: the bright ones as few as they are; most lie toward the band. Spectral colours as
    // the eye sees them (from blue-white O and B to orange-red M).
    const COLOURS: [(f64, [f64; 3]); 7] = [(0.04, [0.62, 0.72, 1.0]), (0.14, [0.75, 0.82, 1.0]), (0.30, [0.95, 0.96, 1.0]), (0.45, [1.0, 0.97, 0.88]), (0.62, [1.0, 0.92, 0.72]), (0.85, [1.0, 0.78, 0.55]), (1.0, [1.0, 0.62, 0.45])];
    for k in 0..6000 {
        let h = hash(s, k, 11, 0x57A);
        let toward_band = unit(hash(h, 1, 0, 0)) < 0.65;
        let d = if toward_band {
            // A direction near the galactic plane (in the galaxy's own frame).
            let lon = std::f64::consts::TAU * unit(hash(h, 2, 0, 0));
            let lat = (unit(hash(h, 3, 0, 0)) - 0.5).signum() * -(1.0 - unit(hash(h, 4, 0, 0))).ln() * 0.12;
            [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()]
        } else {
            norm([unit(hash(h, 2, 0, 0)) - 0.5, unit(hash(h, 3, 0, 0)) - 0.5, unit(hash(h, 4, 0, 0)) - 0.5])
        };
        let (cx, cy) = spot.texel(d);
        let (x, y) = (cx as usize % W, (cy as usize).min(H - 1));
        // (Each star its own distance, its light falling off with its square: most far and faint,
        // a few near and bright, so the field has depth instead of one brightness (29 Dec).)
        let lum = unit(hash(h, 5, 0, 0)).powf(5.0);
        let far = 1.0 + 4.0 * unit(hash(h, 7, 0, 0)).powf(0.6);
        let b = (lum * 0.7 + 0.3) * 1.4 / (far * far);
        let c = COLOURS.iter().find(|(p, _)| unit(hash(h, 6, 0, 0)) <= *p).map_or([1.0; 3], |e| e.1);
        let put = |img: &mut Vec<[f64; 3]>, x: usize, y: usize, a: f64| {
            let p = &mut img[y.min(H - 1) * W + x % W];
            for ch in 0..3 {
                p[ch] += c[ch] * a;
            }
        };
        let a = 0.08 + 1.8 * b;
        put(&mut img, x, y, a);
        // The brightest few: a cross of light (as the eye and the lens make them).
        if b > 0.7 {
            for (dx, dy) in [(1, 0), (0, 1)] {
                put(&mut img, x + dx, y + dy, a * 0.5);
                put(&mut img, (x + W - dx) % W, y.saturating_sub(dy), a * 0.5);
            }
        }
        if b > 0.92 {
            for (dx, dy) in [(2, 0), (0, 2)] {
                put(&mut img, x + dx, y + dy, a * 0.22);
                put(&mut img, (x + W - dx) % W, y.saturating_sub(dy), a * 0.22);
            }
        }
    }
    for j in 0..H {
        for i in 0..W {
            let p = img[j * W + i];
            let c = stepped([p[0] * SKY_DIM, p[1] * SKY_DIM, p[2] * SKY_DIM], i, j, 16.0);
            let k = (j * W + i) * 4;
            px[k..k + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    px
}

/// Light added to the panorama at texel (x, y) (wrapping round in longitude).
fn add_px(img: &mut [[f64; 3]], x: f64, y: f64, c: [f64; 3]) {
    let yi = y.floor() as i64;
    if yi < 0 || yi >= H as i64 {
        return;
    }
    let xi = (x.floor() as i64).rem_euclid(W as i64) as usize;
    let p = &mut img[yi as usize * W + xi];
    for k in 0..3 {
        p[k] += c[k];
    }
}

/// The panorama's light at texel (x, y) dimmed by `k` (0 none, 1 all of it).
fn dim_px(img: &mut [[f64; 3]], x: f64, y: f64, k: f64) {
    let yi = y.floor() as i64;
    if yi < 0 || yi >= H as i64 {
        return;
    }
    let xi = (x.floor() as i64).rem_euclid(W as i64) as usize;
    for c in img[yi as usize * W + xi].iter_mut() {
        *c *= 1.0 - k.clamp(0.0, 1.0);
    }
}

fn rot2(x: f64, y: f64, a: f64) -> (f64, f64) {
    (x * a.cos() + y * a.sin(), -x * a.sin() + y * a.cos())
}

/// A point pushed about by noise (domain warping): what turns blobs into torn clouds.
fn warp(h: u64, x: f64, y: f64, amount: f64) -> (f64, f64) {
    let wx = fbm(h ^ 0xA1, x * 1.7 + 3.1, y * 1.7, 4) - 0.5;
    let wy = fbm(h ^ 0xB2, x * 1.7, y * 1.7 + 7.3, 4) - 0.5;
    (x + wx * amount * 2.0, y + wy * amount * 2.0)
}

/// Ridges of noise (1 on the ridge): threads, lanes and filaments.
fn ridged(h: u64, x: f64, y: f64, oct: u32) -> f64 {
    1.0 - (2.0 * fbm(h, x, y, oct) - 1.0).abs()
}

fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The band a near object is seen in, as if the eye saw past the light humans see (Benjamin,
/// 29 Dec): the space telescopes' false colours, each mapping a cloud's hot heart (t 0) through
/// its body to its cool edge (t 1) onto its own colours.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Band {
    /// The Hubble palette: oxygen teal, hydrogen gold, sulphur rust.
    Hubble,
    /// Two-line (hydrogen and oxygen): cyan heart, pale pink body, deep red edge.
    Bicolour,
    /// Near infrared (Webb): pale blue-white gas, amber body, brown-red dust.
    NearInfrared,
    /// Mid infrared (Spitzer): green heart, orange body, crimson edge.
    MidInfrared,
    /// X-rays (Chandra): white-gold heart, violet body, deep blue edge.
    XRay,
    /// Ultraviolet: white heart, violet-blue body, magenta edge.
    Ultraviolet,
    /// Radio: yellow heart, green body, dark teal edge.
    Radio,
}

impl Band {
    fn pick(u: f64) -> Band {
        // (The Hubble palette most often, the rest alike.)
        const ALL: [Band; 7] = [Band::Hubble, Band::Bicolour, Band::NearInfrared, Band::MidInfrared, Band::XRay, Band::Ultraviolet, Band::Radio];
        if u < 0.34 { Band::Hubble } else { ALL[1 + ((u - 0.34) / 0.66 * 6.0).min(5.0) as usize] }
    }

    fn col(self, t: f64) -> [f64; 3] {
        let stops: [[f64; 3]; 3] = match self {
            Band::Hubble => return hubble(t),
            Band::Bicolour => [[0.35, 0.85, 1.0], [0.92, 0.72, 0.78], [0.85, 0.15, 0.22]],
            Band::NearInfrared => [[0.75, 0.85, 1.0], [1.0, 0.72, 0.36], [0.62, 0.26, 0.12]],
            Band::MidInfrared => [[0.42, 1.0, 0.52], [1.0, 0.6, 0.2], [0.8, 0.12, 0.26]],
            Band::XRay => [[1.0, 0.95, 0.72], [0.66, 0.36, 1.0], [0.2, 0.26, 0.82]],
            Band::Ultraviolet => [[0.95, 0.95, 1.0], [0.56, 0.5, 1.0], [0.72, 0.2, 0.72]],
            Band::Radio => [[1.0, 0.95, 0.32], [0.3, 0.86, 0.42], [0.1, 0.42, 0.5]],
        };
        ramp(&stops, t)
    }
}

/// Three colours spread over t 0..1.
fn ramp(s: &[[f64; 3]; 3], t: f64) -> [f64; 3] {
    let t = t.clamp(0.0, 1.0) * 2.0;
    let (a, b, k) = if t < 1.0 { (s[0], s[1], t) } else { (s[1], s[2], t - 1.0) };
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

/// How an object is coloured: its band close by, fading with distance (`true_k`, 0 to 1) to the
/// light the eye would see from its kind (hydrogen's pink-red, dust's blue, oxygen's green-teal).
struct Look {
    band: Band,
    kind: Kind,
    true_k: f64,
}

impl Look {
    fn col(&self, t: f64) -> [f64; 3] {
        let f = self.band.col(t);
        let seen = match self.kind {
            Kind::Reflection => [0.55, 0.66, 1.0],
            Kind::Planetary => ramp(&[[0.5, 0.95, 0.85], [0.6, 0.8, 0.85], [1.0, 0.36, 0.42]], t),
            Kind::Remnant => ramp(&[[0.55, 0.85, 0.85], [0.95, 0.5, 0.55], [1.0, 0.36, 0.38]], t),
            _ => ramp(&[[0.92, 0.78, 0.9], [1.0, 0.42, 0.52], [0.82, 0.22, 0.32]], t),
        };
        let k = self.true_k;
        [f[0] + (seen[0] - f[0]) * k, f[1] + (seen[1] - f[1]) * k, f[2] + (seen[2] - f[2]) * k]
    }
}

/// One nebula, remnant or dust cloud on the panorama, at `c` (texels), `rad` texels across its
/// main body, lying at `axis` (the band's direction there), `bright` 0..1.
///
/// Benjamin, 29 Dec: "reduce the detail inside far away nebulae. the striation should only be for
/// very close ones. also, fade away from the hubble false color into more traditional full
/// spectrum light as the objects increase in distance from us ... I want some way of making varied
/// objects despite them not looking truly realistic. almost as if the viewer could see in
/// bandwidths that humans can't." So `dist` (kpc) sets how much inner detail it shows (`near`:
/// streaks, pillars and filaments only close by) and how far its colour has gone from its band
/// (each near object seen in a band of its own, `Band`) to the light the eye would see.
#[allow(clippy::too_many_arguments)]
fn dso(img: &mut [[f64; 3]], kind: Kind, h: u64, c: (f64, f64), rad: f64, axis: f64, bright: f64, dist: f64) {
    let u = |k: i64| unit(hash(h, k, 0, 0xD50));
    let near = smooth(2.5, 0.35, dist);
    let look = Look { band: Band::pick(u(90)), kind, true_k: smooth(0.6, 4.0, dist) };
    let hubble = |t: f64| look.col(t);
    // (The octaves of its inner noise: two far off, five close by.)
    let oct = 2 + (3.0 * near).round() as u32;
    // Too small to show a shape: a planetary is then a coloured star; anything else not shown.
    if rad < 1.6 {
        if kind == Kind::Planetary && bright > 0.25 {
            let col = if u(1) < 0.5 { hubble(0.2) } else { hubble(0.5) };
            add_px(img, c.0, c.1, [col[0] * 0.5 * bright, col[1] * 0.5 * bright, col[2] * 0.5 * bright]);
        }
        return;
    }
    let rad = rad.min(240.0);
    // (Each its own lie and stretch: clouds in the disc along the band, the rest any way.)
    let along = matches!(kind, Kind::Emission | Kind::Dark | Kind::Complex | Kind::Reflection);
    let rot = if along { axis + (u(2) - 0.5) * 1.2 } else { std::f64::consts::TAU * u(2) };
    let stretch = match kind {
        Kind::Dark => 1.5 + 2.5 * u(3),
        Kind::Reflection => 1.4 + 2.0 * u(3),
        Kind::Emission | Kind::Complex => 1.0 + 1.4 * u(3),
        _ => 1.0 + 0.4 * u(3),
    };
    let n = (rad * 1.7 * stretch.max(1.0)).ceil() as i64;
    match kind {
        Kind::Emission | Kind::Complex => {
            // A few lobes round the young cluster that lights it; the light by how far from it
            // (oxygen blue near, hydrogen gold, sulphur rust at the edges); dark pillars and lanes
            // cut through it, rimmed bright where they face the cluster.
            let lobes = 2 + (u(4) * if kind == Kind::Complex { 5.0 } else { 3.0 }) as usize;
            let blobs: Vec<(f64, f64, f64)> = (0..lobes).map(|k| {
                let a = std::f64::consts::TAU * u(10 + k as i64);
                let r = 0.55 * u(20 + k as i64).sqrt();
                (a.cos() * r * stretch, a.sin() * r, 0.35 + 0.45 * u(30 + k as i64))
            }).collect();
            let star = (blobs[0].0 * 0.4 + (u(5) - 0.5) * 0.3, blobs[0].1 * 0.4 + (u(6) - 0.5) * 0.3);
            // (Each its own: how dusty, how torn, how fine its grain, how wide its hot heart.)
            let dusty = if u(7) < 0.25 { 0.0 } else { 0.25 + 0.65 * u(71) } * near;
            let torn = (0.15 + 0.5 * u(72)) * (0.4 + 0.6 * near);
            let grain = 2.5 + 4.0 * u(73);
            let heart = 0.45 + 0.8 * u(74);
            for dy in -n..=n {
                for dx in -n..=n {
                    let (x, y) = rot2(dx as f64 / rad, dy as f64 / rad, rot);
                    let (wx, wy) = warp(h, x, y, torn);
                    let body = blobs.iter().map(|&(bx, by, br)| (-(((wx - bx) / stretch).powi(2) + (wy - by).powi(2)) / (br * br)).exp()).fold(0.0, f64::max);
                    if body < 0.02 {
                        continue;
                    }
                    let tex = 0.85 + (fbm(h, wx * grain, wy * grain, oct) - 0.45) * (0.4 + 0.6 * near) * 2.0;
                    let dens = (body * tex.max(0.0)).min(1.4);
                    let ion = ((wx - star.0).hypot(wy - star.1) / heart + (fbm(h ^ 0x33, wx * 3.0, wy * 3.0, 3) - 0.5) * 0.6 * near).clamp(0.0, 1.0);
                    let col = hubble(0.05 + ion * 0.92);
                    // Pillars and lanes: ridges of dust, thicker away from the cluster.
                    let rid = ridged(h ^ 0x77, wx * 1.8, wy * 1.8 + 1.3, 4);
                    let dust = smooth(0.84, 0.96, rid) * dusty * smooth(0.15, 0.55, ion) * body.min(1.0);
                    let rim = (smooth(0.76, 0.84, rid) - smooth(0.84, 0.9, rid)).max(0.0) * smooth(0.1, 0.4, ion) * 0.7 * near * (dusty > 0.0) as i32 as f64;
                    let a = dens * bright * 1.25;
                    dim_px(img, c.0 + dx as f64, c.1 + dy as f64, dust * 0.8);
                    // (Never burnt to white: a soft shoulder over 0.6.)
                    let lit = a * (1.0 - dust) + rim * a;
                    let lit = if lit > 0.6 { 0.6 + (lit - 0.6) / (1.0 + (lit - 0.6) * 2.5) } else { lit };
                    add_px(img, c.0 + dx as f64, c.1 + dy as f64, [col[0] * lit, col[1] * lit, col[2] * lit]);
                }
            }
            // Its young stars, blue-white, round the cluster (picked out only close by).
            for k in 0..((3.0 + u(8) * 8.0) * near) as i64 {
                let (sx, sy) = (star.0 + (u(40 + k) - 0.5) * 0.4, star.1 + (u(60 + k) - 0.5) * 0.4);
                let (px, py) = rot2(sx * rad, sy * rad, -rot);
                add_px(img, c.0 + px, c.1 + py, [0.75 * bright, 0.85 * bright, 1.0 * bright]);
            }
        }
        Kind::Reflection => {
            // Wisps combed one way, blue, brightest round the star that lights them (the
            // Pleiades' veils, the Witch Head).
            for dy in -n..=n {
                for dx in -n..=n {
                    let (x, y) = rot2(dx as f64 / rad, dy as f64 / rad, rot);
                    let (wx, wy) = warp(h, x / stretch, y, 0.25);
                    let r = (wx * wx + wy * wy).sqrt();
                    let env = (1.0 - r).max(0.0);
                    if env <= 0.0 {
                        continue;
                    }
                    let streak = 0.5 + (fbm(h, wx * 1.2, wy * (2.0 + 7.0 * near), oct) - 0.5) * (0.3 + 0.7 * near);
                    let a = env * env * (0.3 + streak) * bright * 0.9;
                    let col = hubble(0.03 + 0.15 * streak);
                    add_px(img, c.0 + dx as f64, c.1 + dy as f64, [col[0] * a * 0.9, col[1] * a * 0.9, col[2] * a]);
                }
            }
            add_px(img, c.0, c.1, [0.9 * bright, 0.95 * bright, 1.0 * bright]);
        }
        Kind::Dark => {
            // Lanes and threads of dust, long and branching, blotting out the stars behind (the
            // Pipe, the dark rifts of the band), a head here and there (the Horsehead).
            for dy in -n..=n {
                for dx in -n..=n {
                    let (x, y) = rot2(dx as f64 / rad, dy as f64 / rad, rot);
                    let (wx, wy) = warp(h, x / stretch, y, 0.45);
                    let env = smooth(1.0, 0.3, (wx * wx + wy * wy).sqrt());
                    if env <= 0.0 {
                        continue;
                    }
                    let lane = smooth(0.74, 0.95, ridged(h, wx * 1.5, wy * 1.5, oct)) * 0.7 * near;
                    let core = smooth(0.48, 0.75, fbm(h ^ 0x9, wx * 1.4, wy * 1.4, oct)) * 0.8;
                    dim_px(img, c.0 + dx as f64, c.1 + dy as f64, (lane + core).min(0.92) * env);
                }
            }
        }
        Kind::Planetary => {
            // A ring (the Helix, the Ring), an hourglass (the Butterfly, the Hourglass) or nested
            // shells (the Cat's Eye): oxygen blue inside, hydrogen and sulphur rims outside.
            let shape = (u(9) * 3.0) as u32;
            for dy in -n..=n {
                for dx in -n..=n {
                    let (x, y) = rot2(dx as f64 / rad, dy as f64 / rad, rot);
                    let (wx, wy) = warp(h, x, y, 0.08);
                    let r = (wx * wx / (stretch * stretch) + wy * wy).sqrt();
                    let nz = 0.5 + (fbm(h, wx * 5.0, wy * 5.0, 3) - 0.5) * near;
                    let (inner, rim) = match shape {
                        0 => ((1.0 - ((r - 0.6) / 0.3).abs()).max(0.0), (1.0 - ((r - 0.88) / 0.1).abs()).max(0.0)),
                        1 => {
                            let lobe = ((wx.abs() - 0.45).powi(2) / 0.16 + wy.powi(2) / (0.05 + 0.5 * wx.abs())).sqrt();
                            ((1.0 - lobe).max(0.0), (1.0 - ((lobe - 0.9) / 0.15).abs()).max(0.0) * 0.8)
                        }
                        _ => ((1.0 - r / 0.5).max(0.0), ((1.0 - ((r - 0.7) / 0.08).abs()).max(0.0) + (1.0 - ((r - 0.95) / 0.06).abs()).max(0.0)) * 0.6),
                    };
                    let a = bright.max(0.4) * (0.7 + 0.6 * nz);
                    let (ci, co) = (hubble(0.12), hubble(0.85));
                    add_px(img, c.0 + dx as f64, c.1 + dy as f64, [(ci[0] * inner + co[0] * rim) * a * 0.6, (ci[1] * inner + co[1] * rim) * a * 0.6, (ci[2] * inner + co[2] * rim) * a * 0.6]);
                }
            }
            add_px(img, c.0, c.1, [0.8 * bright, 0.9 * bright, 1.0 * bright]);
        }
        _ => {
            // A supernova's remnant: a shell of tangled filaments, broken into arcs (the Veil),
            // oxygen teal on the shocked edge and hydrogen red behind it; a small young one
            // filled, its filaments round a blue glow (the Crab).
            let young = u(9) < 0.3;
            for dy in -n..=n {
                for dx in -n..=n {
                    let (x, y) = rot2(dx as f64 / rad, dy as f64 / rad, rot);
                    let (wx, wy) = warp(h, x, y, 0.12);
                    let r = (wx * wx + wy * wy).sqrt();
                    let th = wy.atan2(wx);
                    let fil = ridged(h, wx * 6.0, wy * 6.0, oct).powf(1.0 + 5.0 * near) * (0.5 + 0.5 * near) + 0.25 * (1.0 - near);
                    let a = if young {
                        let fill = (1.0 - r).max(0.0);
                        let col = hubble(0.6 + 0.3 * fil);
                        let glow = (1.0 - r / 0.5).max(0.0).powi(2) * 0.4;
                        add_px(img, c.0 + dx as f64, c.1 + dy as f64, [0.4 * glow * bright, 0.6 * glow * bright, 1.0 * glow * bright]);
                        let k = fill * fil * bright * 0.9;
                        [col[0] * k, col[1] * k, col[2] * k]
                    } else {
                        let shell = (1.0 - ((r - 0.85) / 0.22).abs()).max(0.0);
                        let arcs = smooth(0.35, 0.6, fbm(h ^ 0x5, th.cos() * 2.0 + 5.0, th.sin() * 2.0, 3));
                        let k = shell * arcs * fil * bright * 1.1;
                        let edge = smooth(0.8, 0.95, r);
                        let (teal, red) = (hubble(0.25), hubble(0.95));
                        [(teal[0] * edge + red[0] * (1.0 - edge)) * k, (teal[1] * edge + red[1] * (1.0 - edge)) * k, (teal[2] * edge + red[2] * (1.0 - edge)) * k]
                    };
                    add_px(img, c.0 + dx as f64, c.1 + dy as f64, a);
                }
            }
        }
    }
}

/// A galaxy far off the band at `c`, `size` texels across: kind 0 a spiral face-on, 1 a disc
/// edge-on with its dust lane, 2 an elliptical. Small ones are specks whatever they are.
fn galaxy_far(img: &mut [[f64; 3]], h: u64, c: (f64, f64), size: f64, kind: u32) {
    let u = |k: i64| unit(hash(h, k, 0, 0x6A1));
    let rot = std::f64::consts::PI * u(1);
    let tilt = match kind {
        1 => 0.12 + 0.12 * u(2),
        2 => 0.55 + 0.4 * u(2),
        _ => 0.45 + 0.5 * u(2),
    };
    let n = (size * 1.2).ceil() as i64 + 1;
    for dy in -n..=n {
        for dx in -n..=n {
            let (x, y) = rot2(dx as f64, dy as f64, rot);
            let (x, y) = (x / size, y / (size * tilt));
            let r = (x * x + y * y).sqrt();
            if r > 1.2 {
                continue;
            }
            let core = (-(r / 0.18).powi(2)).exp();
            let a = match kind {
                0 => {
                    // Two arms winding out, knotted with blue star birth (Andromeda, M51).
                    let th = y.atan2(x);
                    let arm = ((2.0 * th - 6.0 * r.max(0.05).ln() + u(3) * 6.0).cos() * 0.5 + 0.5).powf(3.0);
                    let disc = (1.0 - r).max(0.0);
                    let knots = fbm(h, x * 6.0, y * 6.0, 3);
                    let blue = arm * disc * knots;
                    add_px(img, c.0 + dx as f64, c.1 + dy as f64, [0.35 * blue, 0.55 * blue, 0.9 * blue]);
                    core * 0.9 + disc * 0.25 + arm * disc * 0.35
                }
                1 => {
                    // A thin disc, a bulge, a dark lane along its middle (the Sombrero, NGC 891).
                    let disc = (1.0 - r).max(0.0);
                    let lane = 1.0 - 0.75 * (-(y / 0.22).powi(2)).exp() * smooth(0.15, 0.3, x.abs());
                    (core * 0.9 + disc * 0.5) * lane
                }
                _ => {
                    // An elliptical: a smooth glow falling off (M87).
                    (1.0 - r).max(0.0).powf(2.2) * 0.9 + core * 0.4
                }
            };
            let a = a * if size < 4.0 { 0.5 } else { 0.8 };
            add_px(img, c.0 + dx as f64, c.1 + dy as f64, [0.95 * a, 0.86 * a, 0.75 * a]);
        }
    }
}

/// The galaxy every player shares (data/campaign.toml `galaxy = "shared"`).
pub const HOME_GALAXY: u64 = dft_sim::master::SHARED_GALAXY;

/// The playthrough's galaxy (its book's `galaxy`, set when the campaign starts; 0 none).
pub static GALAXY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The galaxy to draw: the playthrough's, or the shared one outside a campaign.
pub fn current() -> u64 {
    match GALAXY.load(std::sync::atomic::Ordering::Relaxed) {
        0 => HOME_GALAXY,
        g => g,
    }
}

#[cfg(test)]
mod tests {
    /// (Not a check: the sky for a few bodies, raw RGBA in out/galaxy/sky-<seed>.rgba, for review.)
    #[test]
    #[ignore]
    fn sky_pictures() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("out").join("galaxy");
        std::fs::create_dir_all(&dir).unwrap();
        for seed in [3007u64, 1001, 42] {
            let t = std::time::Instant::now();
            let px = super::sky(super::HOME_GALAXY, seed, 1.0);
            eprintln!("sky for {seed}: {:.2} s", t.elapsed().as_secs_f64());
            std::fs::write(dir.join(format!("sky-{seed}-{}x{}.rgba", super::W, super::H)), px).unwrap();
        }
    }
}

/// Where on the panorama the view first looks (texels): along the band, 35 degrees from the
/// galaxy's core, so the band crosses the view with the bulge's glow in it.
pub fn view_start(galaxy_seed: u64, body_seed: u64) -> (f64, f64) {
    let g = Galaxy::new(galaxy_seed);
    let spot = Spot::for_body(&g, body_seed);
    let c = norm([-spot.pos[0], -spot.pos[1], 0.0]);
    let t = norm(cross([0.0, 0.0, 1.0], c));
    let a = 35f64.to_radians();
    spot.texel([c[0] * a.cos() + t[0] * a.sin(), c[1] * a.cos() + t[1] * a.sin(), 0.0])
}
