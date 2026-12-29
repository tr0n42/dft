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
        // The band tilted across the view: the view's pole tipped from the galaxy's by 50-70
        // degrees, turned about it by the seed.
        let tilt = (50.0 + 20.0 * u(4)).to_radians();
        let spin = std::f64::consts::TAU * u(5);
        let _ = g;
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

/// The sky for a body: the panorama's RGBA, W by H, made on the calling thread (a second or so:
/// start it on another). `band` scales the galaxy's diffuse light (the band, its bulge and star
/// clouds; not the stars or nebulae): 1 as seen from home, less in a run, where ships cross it.
pub fn sky(galaxy_seed: u64, body_seed: u64, band: f64) -> Vec<u8> {
    let g = Galaxy::new(galaxy_seed);
    let spot = Spot::for_body(&g, body_seed);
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
    let s = galaxy_seed ^ body_seed.rotate_left(17);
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
    // Nebulae: the galaxy's own (`Galaxy::features`, shared with the Gateway's map), those near
    // enough to show, seen through the dust between.
    let feats = g.features();
    for f in feats.iter().filter(|f| matches!(f.kind, Kind::Emission | Kind::Reflection | Kind::Dark | Kind::Planetary | Kind::Remnant | Kind::Complex)) {
        let h = f.seed;
        let p = f.pos;
        let v = [p[0] - spot.pos[0], p[1] - spot.pos[1], p[2] - spot.pos[2]];
        let dist = dot(v, v).sqrt();
        if dist < 1e-6 || (f.kind == Kind::Planetary && dist > 3.0) {
            continue;
        }
        let d = norm(v);
        let size_kpc = f.size;
        let (col, mode) = match f.kind {
            Kind::Emission | Kind::Complex => ([1.0, 0.28, 0.32], 0),
            Kind::Reflection => ([0.38, 0.55, 1.0], 0),
            Kind::Dark => ([0.0, 0.0, 0.0], 1),
            Kind::Planetary => ([0.35, 1.0, 0.8], 2),
            _ => ([1.0, 0.45, 0.4], 3),
        };
        let ang = (size_kpc / dist).atan();
        let rad_px = ang / std::f64::consts::PI * H as f64;
        if rad_px < 2.0 && mode != 2 {
            continue;
        }
        let rad_px = (rad_px * 1.6).clamp(3.0, 220.0);
        let (cx, cy) = spot.texel(d);
        let (_, _, t) = march(&g, spot.pos, d, dist);
        // (Fainter the farther: the near ones bright, the far ones a ghost (29 Dec, by distance).)
        let near = (0.6 / dist).sqrt().clamp(0.2, 1.0);
        let bright = (t.powf(0.5) * f.bright * near).min(1.0);
        let n = (rad_px * 1.6).ceil() as i64;
        for dy in -n..=n {
            for dx in -n..=n {
                let (x, y) = (cx as i64 + dx, cy as i64 + dy);
                if y < 0 || y >= H as i64 {
                    continue;
                }
                let x = x.rem_euclid(W as i64) as usize;
                let y = y as usize;
                let rr = ((dx * dx + dy * dy) as f64).sqrt() / rad_px;
                let nz = fbm(h, dx as f64 / (rad_px * 0.45).max(1.0), dy as f64 / (rad_px * 0.45).max(1.0), 4);
                let px_ = &mut img[y * W + x];
                match mode {
                    0 => {
                        let a = ((1.0 - rr) * 1.4 + (nz - 0.5) * 1.6).clamp(0.0, 1.0) * bright;
                        // (Hubble colours by place in the cloud: core blue, body gold, edge rust.)
                        let t = (rr * 0.55 + 0.15 + (nz - 0.5) * 2.4).clamp(0.0, 1.0) * if f.kind == Kind::Reflection { 0.35 } else { 1.0 };
                        let hc = hubble(t);
                        let _ = col;
                        for c in 0..3 {
                            px_[c] += hc[c] * a;
                        }
                    }
                    1 => {
                        let a = ((1.0 - rr) * 1.5 + (nz - 0.5) * 1.8).clamp(0.0, 1.0) * 0.92;
                        for c in px_.iter_mut() {
                            *c *= 1.0 - a;
                        }
                    }
                    2 => {
                        let shell = (1.0 - ((rr - 0.75) / 0.25).abs()).clamp(0.0, 1.0);
                        let rim = (1.0 - ((rr - 0.95) / 0.12).abs()).clamp(0.0, 1.0);
                        let b = bright.max(0.5);
                        let (inner, outer) = (hubble(0.12), hubble(0.85));
                        for c in 0..3 {
                            px_[c] += (inner[c] * shell + outer[c] * rim) * b;
                        }
                    }
                    _ => {
                        let shell = (1.0 - ((rr - 0.85) / 0.18).abs()).clamp(0.0, 1.0);
                        let fil = ((nz - 0.45) * 4.0).clamp(0.0, 1.0);
                        let a = shell * fil * bright;
                        let hc = hubble(0.2 + 0.75 * (rr + (nz - 0.5) * 0.6));
                        for c in 0..3 {
                            px_[c] += hc[c] * a;
                        }
                    }
                }
            }
        }
    }
    // Globular clusters: the galaxy's own, old and round in the halo round the core; the dwarf
    // galaxies circling it, as wide soft clouds of stars.
    for f in feats.iter().filter(|f| f.kind == Kind::Globular) {
        let h = f.seed;
        let v = [f.pos[0] - spot.pos[0], f.pos[1] - spot.pos[1], f.pos[2] - spot.pos[2]];
        let dist = dot(v, v).sqrt().max(1e-3);
        let d = norm(v);
        let (cx, cy) = spot.texel(d);
        let rad = ((f.size / dist).atan() / std::f64::consts::PI * H as f64 * 4.0).clamp(1.2, 6.0);
        if f.bright * (8.0 / dist).min(1.0) < 0.6 {
            continue;
        }
        let n = (rad * 2.0) as i64;
        for dy in -n..=n {
            for dx in -n..=n {
                let y = cy as i64 + dy;
                if y < 0 || y >= H as i64 {
                    continue;
                }
                let x = (cx as i64 + dx).rem_euclid(W as i64) as usize;
                let rr = ((dx * dx + dy * dy) as f64).sqrt() / rad;
                let a = (1.0 - rr).max(0.0).powf(1.5) * 0.8 * if unit(hash(h, dx, dy, 5)) < 0.7 { 1.0 } else { 0.4 };
                let p = &mut img[y as usize * W + x];
                p[0] += 1.0 * a;
                p[1] += 0.9 * a;
                p[2] += 0.7 * a;
            }
        }
    }
    for f in feats.iter().filter(|f| f.kind == Kind::Dwarf) {
        let v = [f.pos[0] - spot.pos[0], f.pos[1] - spot.pos[1], f.pos[2] - spot.pos[2]];
        let dist = dot(v, v).sqrt().max(1.0);
        let d = norm(v);
        let (cx, cy) = spot.texel(d);
        let rad = ((f.size / dist).atan() / std::f64::consts::PI * H as f64).clamp(4.0, 60.0);
        let n = (rad * 1.3) as i64;
        for dy in -n..=n {
            for dx in -n..=n {
                let y = cy as i64 + dy;
                if y < 0 || y >= H as i64 {
                    continue;
                }
                let x = (cx as i64 + dx).rem_euclid(W as i64) as usize;
                let rr = ((dx * dx + dy * dy) as f64).sqrt() / rad;
                let nz = fbm(f.seed, dx as f64 / (rad * 0.4), dy as f64 / (rad * 0.4), 4);
                let a = ((1.0 - rr) * 1.2 + (nz - 0.5) * 1.4).clamp(0.0, 1.0) * 0.35 * f.bright;
                let p = &mut img[y as usize * W + x];
                p[0] += 0.85 * a;
                p[1] += 0.85 * a;
                p[2] += 0.95 * a;
            }
        }
    }
    // Galaxies far off the band: small smudges, and one big enough to show its shape.
    for k in 0..10 {
        let h = hash(s, k, 9, 0x6A);
        let mut d = norm([unit(hash(h, 1, 0, 0)) - 0.5, unit(hash(h, 2, 0, 0)) - 0.5, unit(hash(h, 3, 0, 0)) - 0.5]);
        if d[2].abs() < 0.35 {
            d[2] = 0.35_f64.copysign(d[2] + 1e-9) + d[2];
            d = norm(d);
        }
        let (cx, cy) = spot.texel(d);
        let big = k == 0;
        let (ra, rb) = if big { (26.0, 8.0) } else { (2.0 + 3.0 * unit(hash(h, 4, 0, 0)), 1.0 + 1.2 * unit(hash(h, 5, 0, 0))) };
        let rot = std::f64::consts::PI * unit(hash(h, 6, 0, 0));
        let n = ra.ceil() as i64 + 1;
        for dy in -n..=n {
            for dx in -n..=n {
                let y = cy as i64 + dy;
                if y < 0 || y >= H as i64 {
                    continue;
                }
                let x = (cx as i64 + dx).rem_euclid(W as i64) as usize;
                let (u, v) = (dx as f64 * rot.cos() + dy as f64 * rot.sin(), -dx as f64 * rot.sin() + dy as f64 * rot.cos());
                let e = ((u / ra).powi(2) + (v / rb).powi(2)).sqrt();
                if e > 1.0 {
                    continue;
                }
                let lane = if big { 1.0 - 0.6 * (-(v / (rb * 0.18)).powi(2)).exp() * (e > 0.25) as i32 as f64 } else { 1.0 };
                let a = (1.0 - e).powf(1.8) * if big { 0.9 } else { 0.5 } * lane;
                let p = &mut img[y as usize * W + x];
                p[0] += 0.95 * a;
                p[1] += 0.85 * a;
                p[2] += 0.8 * a;
            }
        }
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
