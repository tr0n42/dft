//! The swarm building something: its own drones streaming up out of the band to the build site,
//! engulfing it while it is built, then streaming back into the band (Benjamin, 21 Dec: "The
//! swarm needs to stream up to the energy storage building site and engulf the area like it does
//! with the cargo ship. Haulers need to be built by the swarm like the cargo ship"; the builders
//! in "higher res models like the swarm elements themselves ... procedural").
//!
//! One picture for every build, the cargo ships (storage.rs), the energy storage ships
//! (eships.rs, drawn round them by drones.rs) and the haulers (drones.rs): each a `Site`. The
//! drones are the band's own (swarmview `Painter`), each a formula of its number: where in the
//! band it comes from (a thick place near the site: swarmview `thick_a`), its place on the sleeve
//! round the site, its kind and depth. Nothing appears from nowhere: they come out of the band
//! and go back into it.

use crate::swarmview::{Painter, Shape};

/// A build under way.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    /// Its number (each its own drones).
    pub id: u64,
    /// Its middle (world m), half its length and height (m), and the way its length lies
    /// (radians from +x).
    pub mid: (f64, f64),
    pub half_len: f64,
    pub half_h: f64,
    pub angle: f64,
    /// Seconds since the build began, when it is done, and how long the swarm takes to go back
    /// after (s).
    pub t: f64,
    pub build_s: f64,
    pub after_s: f64,
}

impl Site {
    /// Whether anything of it is still drawn.
    pub fn live(&self) -> bool {
        self.t >= 0.0 && self.t < self.build_s + self.after_s
    }
}

/// How long the drones take to come up from the band (s), at most.
const COME_S: f64 = 3.0;

/// Draw the swarm building `site`: drones on the sleeve's far side into `back` (behind what is
/// built), the near side into `front`. `members` counts drones drawn in full (`Painter::paint`).
#[allow(clippy::too_many_arguments)]
pub fn draw_site(painter: &Painter, sh: &Shape, site: &Site, front: (&mut Vec<[f32; 3]>, &mut Vec<[f32; 4]>), back: (&mut Vec<[f32; 3]>, &mut Vec<[f32; 4]>), members: &mut usize) {
    if !site.live() || !sh.exists() {
        return;
    }
    let (fp, fc) = front;
    let (bp, bc) = back;
    let real = painter.real;
    let come_s = COME_S.min(0.3 * site.build_s.max(0.1));
    let (ca, sa) = (site.angle.cos(), site.angle.sin());
    let to_world = |lx: f64, ly: f64| (site.mid.0 + lx * ca - ly * sa, site.mid.1 + lx * sa + ly * ca);
    let (fw, fh) = (site.half_len * 2.0, site.half_h * 2.0);
    // (As many as wrap it loosely: thin enough to see the build through.)
    let n = (55.0 * (site.half_len * site.half_h).sqrt()).clamp(80.0, 1400.0) as u64;
    let site_a = site.mid.1.atan2(site.mid.0);
    let unit = |i: u64, k: u64| crate::rnd::unit(site.id ^ i.wrapping_mul(0x9E37_79B9), k);
    for i in 0..n {
        let (u1, u2, u3, u4) = (unit(i, 1), unit(i, 2), unit(i, 3), unit(i, 4));
        // Its place on the sleeve: wheeling round the site as round a cylinder lying along it.
        let lx = (u1 - 0.5) * fw * 1.15 + (real * (0.3 + 0.4 * u3) + u2 * 6.28).sin() * 1.2;
        let th = u2 * std::f64::consts::TAU + real * (1.6 + 0.9 * u3) / (site.half_len / 12.0).max(1.0).sqrt();
        let along = (2.0 * lx.abs() / (fw * 1.15)).min(1.0);
        let rad = fh * 0.62 * (0.88 + 0.22 * u3) * (1.0 - along.powi(6)).max(0.0).powf(0.3) + 2.0;
        let on = to_world(lx, th.sin() * rad);
        // Where in the band it comes from and goes back to: a thick place near the site.
        let a = sh.thick_a(site_a + (u4 - 0.5) * 2.0 * (site.half_len * 3.0 + 60.0) / sh.alt.max(1.0));
        let (mid, half) = sh.at(a);
        let r = mid + (unit(i, 5) - 0.5) * half;
        let home = (a.cos() * r, a.sin() * r);
        // Coming (each a moment after the last), wheeling, going back.
        let stagger = 0.5 * unit(i, 6);
        let k = if site.t < site.build_s {
            ((site.t / come_s - stagger) / (1.0 - 0.5)).clamp(0.0, 1.0)
        } else {
            1.0 - (((site.t - site.build_s) / site.after_s.max(0.1) - stagger) / (1.0 - 0.5)).clamp(0.0, 1.0)
        };
        if k <= 0.0 {
            continue;
        }
        let e = k * k * (3.0 - 2.0 * k);
        // (A little arc on the way, each its own side.)
        let bow = (std::f64::consts::PI * e).sin() * 25.0 * (unit(i, 7) - 0.5);
        let (dx, dy) = (on.0 - home.0, on.1 - home.1);
        let d = dx.hypot(dy).max(1e-6);
        let p = (home.0 + dx * e - dy / d * bow, home.1 + dy * e + dx / d * bow);
        // Heading: round the sleeve once there, along its way on the way.
        let dir = if k >= 1.0 {
            let (dl0, dl1) = (0.15, th.cos());
            let dn = (dl0 * dl0 + dl1 * dl1).sqrt().max(1e-6);
            ((ca * dl0 - sa * dl1) / dn, (sa * dl0 + ca * dl1) / dn)
        } else if site.t < site.build_s {
            (dx / d, dy / d)
        } else {
            (-dx / d, -dy / d)
        };
        let near = th.cos() >= 0.0 || k < 1.0;
        let kind = if unit(i, 8) < 0.06 { 3 } else if unit(i, 8) < 0.3 { 1 } else if unit(i, 8) < 0.42 { 2 } else { 0 };
        let key = site.id.wrapping_mul(31) ^ i << 12 ^ 0xB11D;
        if near {
            painter.paint(fp, fc, members, key, kind, 2, p.0, p.1, dir);
        } else {
            painter.paint(bp, bc, members, key, kind, 0, p.0, p.1, dir);
        }
    }
}
