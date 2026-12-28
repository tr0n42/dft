//! The shepherd (Benjamin, 28 Dec: "a single use unit that flies down from
//! the swarm, uses specialty lasers to cut a solid sphere of material out of
//! the ground, then attaches a towing beam to it and flies directly back to
//! the master swarm, cashing in the material 1 for 1 back home."), a lottery
//! unit (docs/design/unit-roster.md; the art director's "halter",
//! docs/art-direction/2026-12-28-unit-set/direction.md).
//!
//! It hovers over its spot and its three laser arms cut a one-block kerf
//! round a circle of ground (the sphere's cross-section, its top at the
//! surface), the kerf's rock melted to the rock's own glass as the arms pass
//! (booked as a change in place): the hole's lining. The ball inside lifts
//! out whole (its cells lifted, booked as in the air, kept with their colours
//! to draw), some of the hole's upper lip slumps in, and it tows the ball
//! straight up past the mother swarm and away. Gone, the ball is booked off
//! the body (as sent up) and onto `Units::towed_home`, which the run's report
//! carries home past the pulse (master.rs `finish_run`): none of it burned.
//! Single use: done after one sphere, it never comes back.
//!
//! States: 1 taking station over the spot, 2 cutting, 3 lifting (one step),
//! 4 towing. `mark` the ball's middle, `a` its radius, `b` the cut's
//! progress (0-1), `c` the ball's kg, `d` the climb's speed (m/s). `pts` the
//! ball's cells once lifted, packed: x = material * 256 + (dx + 128),
//! y = colour (0xRRGGBB) * 256 + (dy + 128), (dx, dy) from the middle's cell.

use super::*;
use crate::world::Look;

/// How high it hovers over the ball's top while cutting (m), how far over
/// the mother swarm it climbs before it is gone (m).
const STATION_M: f64 = 8.0;
const GONE_PAST_M: f64 = 700.0;

impl Sim {
    pub(super) fn shepherd_step(&mut self, r: &mut Rig) {
        // Upgradeable: the ball's radius, the cut's time.
        let radius = self.world.tune.get("shepherd_radius_m", 7.0).clamp(2.0, 40.0);
        let cut_s = self.world.tune.get("shepherd_cut_s", 8.0).max(1.0);
        let a = r.pos.1.atan2(r.pos.0);
        let rr = len(r.pos).max(1.0);
        let up = (r.pos.0 / rr, r.pos.1 / rr);
        match r.state {
            1 => {
                if r.a <= 0.0 {
                    // The ball: its top at the ground.
                    let g = self.rig_ground(a);
                    let gr = len(g).max(1.0);
                    let u = (g.0 / gr, g.1 / gr);
                    r.mark = (g.0 - u.0 * (radius + 0.5), g.1 - u.1 * (radius + 0.5));
                    r.a = radius;
                    r.goal = (g.0 + u.0 * STATION_M, g.1 + u.1 * STATION_M);
                }
                if approach(&mut r.pos, r.goal, 6.0) {
                    self.rig_set(r, 2);
                }
            }
            2 => {
                // The kerf: the ring just outside the ball, swept by three
                // arms a third of the way round each; what they swept last
                // second melts to glass (the screen's beams sweep this
                // second's share as the sim moves on).
                let was = r.b;
                self.shepherd_kerf(r.mark, r.a, was);
                r.b = (r.b + 1.0 / cut_s).min(1.0);
                if r.b >= 1.0 {
                    self.rig_set(r, 3);
                }
            }
            3 => {
                // The last of the kerf glazed, the ball lifts out whole.
                self.shepherd_kerf(r.mark, r.a, 1.0);
                let rad = r.a;
                let c0 = cell_of(r.mark);
                let k = rad.ceil() as i64 + 1;
                let mut kg = 0.0;
                r.pts.clear();
                for dy in -k..=k {
                    for dx in -k..=k {
                        let c = (c0.0 + dx, c0.1 + dy);
                        let d = ((c.0 as f64 + 0.5 - r.mark.0).powi(2) + (c.1 as f64 + 0.5 - r.mark.1).powi(2)).sqrt();
                        if d > rad {
                            continue;
                        }
                        let m = self.world.material(c.0, c.1);
                        if m == VACUUM || self.world.planet.mats.get(m).state == State::Liquid {
                            continue;
                        }
                        let rgb = crate::render::colour(&self.world.planet, m, c.0, c.1);
                        if self.world.lift_cell(c.0, c.1).is_none() {
                            continue;
                        }
                        self.undope(c, false);
                        self.cell_lifted(c);
                        kg += self.world.planet.mats.get(m).density;
                        let col = ((rgb[0] as u32) << 16 | (rgb[1] as u32) << 8 | rgb[2] as u32) as f64;
                        r.pts.push((m as f64 * 256.0 + (dx + 128) as f64, col * 256.0 + (dy + 128) as f64));
                    }
                }
                r.c = kg;
                r.worked_kg = kg;
                // The hole's upper lip fails here and there: glass and rock
                // over the open hole crumble and slump in.
                for (c, phi) in self.shepherd_ring(r.mark, rad + 1.0) {
                    let top = (phi - std::f64::consts::PI).abs() < 1.0;
                    if top && crate::noise::unit(rig_hash(r.seed, c.0, c.1)) < 0.5 {
                        self.rig_loosen(c);
                    }
                }
                if std::env::var_os("DFT_RIGDBG").is_some() {
                    eprintln!("  shepherd lifted {} cells, {:.0} kg", r.pts.len(), kg);
                }
                r.d = 0.0;
                self.rig_set(r, 4);
            }
            4 => {
                // Slowly out of the hole, then faster and faster up and away.
                r.d = if r.d <= 0.0 { 1.5 } else { (r.d * 2.0).min(120.0) };
                r.pos = (r.pos.0 + up.0 * r.d, r.pos.1 + up.1 * r.d);
                if len(r.pos) > self.mother_radius() + GONE_PAST_M {
                    self.shepherd_gone(r);
                }
            }
            _ => self.rig_set(r, 1),
        }
    }

    /// The kerf's cells: those in the one-block ring just outside the ball
    /// of radius `rad` round `c0`, with each one's angle from straight down
    /// (0 to 2 pi, either way round alike).
    fn shepherd_ring(&self, c0: (f64, f64), rad: f64) -> Vec<((i64, i64), f64)> {
        let mut out = Vec::new();
        let k = rad.ceil() as i64 + 2;
        let (cx, cy) = (c0.0.floor() as i64, c0.1.floor() as i64);
        let rr = len(c0).max(1.0);
        let (ux, uy) = (c0.0 / rr, c0.1 / rr);
        for dy in -k..=k {
            for dx in -k..=k {
                let c = (cx + dx, cy + dy);
                let (px, py) = (c.0 as f64 + 0.5 - c0.0, c.1 as f64 + 0.5 - c0.1);
                let d = (px * px + py * py).sqrt();
                if d <= rad || d > rad + 1.0 {
                    continue;
                }
                // (Its angle round from straight down, toward the body's middle.)
                let down = -(px * ux + py * uy);
                let side = px * -uy + py * ux;
                let phi = side.atan2(down).rem_euclid(std::f64::consts::TAU);
                out.push((c, phi));
            }
        }
        out
    }

    /// The kerf's cells the arms have swept up to `upto` (0-1 of each
    /// arm's third of the ring) melted to glass.
    fn shepherd_kerf(&mut self, c0: (f64, f64), rad: f64, upto: f64) {
        for (c, phi) in self.shepherd_ring(c0, rad) {
            let k = (phi / (std::f64::consts::TAU / 3.0)).fract();
            if k < upto && self.world.look(c.0, c.1) != Look::GLASS {
                self.shepherd_glaze(c);
            }
        }
    }

    /// A kerf cell melted to its rock's glass (booked as a change in place).
    fn shepherd_glaze(&mut self, c: (i64, i64)) {
        let m = self.world.material(c.0, c.1);
        if m == VACUUM {
            return;
        }
        let mat = self.world.planet.mats.get(m);
        if !matches!(mat.state, State::Solid | State::Powder) {
            return;
        }
        if let Some(g) = self.world.planet.mats.glass_of(m) {
            self.world.change_cell(c.0, c.1, g);
        }
        self.loose.remove(&c);
        self.world.set_look(c.0, c.1, Look::GLASS);
    }

    /// Past the mother swarm and away: the ball off the body's books and
    /// onto the run's towed account, and the shepherd gone for good.
    fn shepherd_gone(&mut self, r: &mut Rig) {
        let n = self.world.planet.mats.len();
        if self.units.towed_home.len() < n {
            self.units.towed_home.resize(n, 0.0);
        }
        for &(x, _) in &r.pts {
            let m = (x / 256.0).floor() as usize as crate::materials::MatId;
            self.world.send_up_aloft(m);
            if let Some(v) = self.units.towed_home.get_mut(m as usize) {
                *v += self.world.planet.mats.get(m).density;
            }
        }
        self.director_log_push(format!("a shepherd tows {:.0} t home", r.c / 1000.0));
        r.pts.clear();
        r.kind = None;
    }

    /// What the shepherds towed home this run, by material (kg).
    pub fn towed_home(&self) -> std::collections::BTreeMap<String, f64> {
        let mats = &self.world.planet.mats;
        self.units.towed_home.iter().enumerate().filter(|(_, kg)| **kg > 0.0).map(|(m, &kg)| (mats.get(m as crate::materials::MatId).name.clone(), kg)).collect()
    }
}
