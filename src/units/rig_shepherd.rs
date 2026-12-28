//! The shepherd (Benjamin, 28 Dec: "a single use unit that flies down from
//! the swarm, uses specialty lasers to cut a solid sphere of material out of
//! the ground, then attaches a towing beam to it and flies directly back to
//! the master swarm, cashing in the material 1 for 1 back home."), a lottery
//! unit (docs/design/unit-roster.md; the art director's "halter",
//! docs/art-direction/2026-12-28-unit-set/direction.md).
//!
//! It hovers over its spot and its three laser arms cut a kerf round the ball
//! of ground (its top at the surface): round its lower half, then straight up
//! from its equator to the surface either side, so nothing over its shoulders
//! holds it (the accuracy critic, 28 Dec: the ball came up through 21 cells of
//! solid rock). Each arm sweeps a third of that U; the kerf's rock melts to
//! the rock's own glass as the arms pass (booked as a change in place), the
//! hole's lining. The kerf is paid as the ion cannon's wall is: a 5 mm skin
//! melted (`SKIN_PAID_M`), drawn a block wide; short of energy the arms wait.
//!
//! Then the break-free (the art director's answer 4 to the cinematic critic):
//! a second's strain (state 3), the snap, the wedges between the ball and the
//! kerf's walls peeling off and falling back into the hole as rubble (the cut
//! ground's own cells, `rig_throw`), and the ball climbing; the hole's lip
//! slumps in two or three times over the next five seconds. The climb pays
//! the lift at the body's pull every second, and past the mother swarm what
//! is left of the escape (g R a kg; the accuracy critic: the tow was free);
//! short of energy it hangs where it is. Gone, the ball is booked off the
//! body (as sent up) and onto `Units::towed_home`, which the run's report
//! carries home past the pulse (master.rs `finish_run`): none of it burned.
//! Single use: done after one sphere, it never comes back.
//!
//! States: 1 taking station over the spot, 2 cutting, 3 straining (a
//! second; the ball is cut free and on the beam, drawn in its place), 4 towing. `mark` the ball's middle, `a` its radius, `b` the cut's
//! progress (0-1), `c` the ball's kg, `d` the climb's speed (m/s). `pts` the
//! ball's cells once lifted, packed: x = material * 256 + (dx + 128),
//! y = colour (0xRRGGBB) * 256 + (dy + 128), (dx, dy) from the middle's cell.

use super::*;
use crate::world::Look;

/// How high it hovers over the ball's top while cutting (m), how far over
/// the mother swarm it climbs before it is gone (m).
const STATION_M: f64 = 8.0;
const GONE_PAST_M: f64 = 700.0;
/// The kerf's skin melted and paid for (m; the ion cannon's), and melting rock (J/kg).
const SKIN_PAID_M: f64 = 0.005;
const E_MELT_J_KG: f64 = 1.6e6;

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
                // The kerf, swept by three arms a third of the U each; what they swept by the
                // end of last second melts to glass, paid for (the screen's beams sweep this
                // second's share as the sim moves on).
                let was = r.b;
                if !self.shepherd_kerf(r.mark, r.a, was) {
                    return;
                }
                if was >= 1.0 {
                    // The last of the kerf glazed: the beam latches and takes the ball's weight
                    // (cut free, it is off the ground's books from here), a second's strain.
                    self.shepherd_lift(r);
                    self.rig_set(r, 3);
                    return;
                }
                r.b = (r.b + 1.0 / cut_s).min(1.0);
            }
            3 => {
                // It snaps free: the wedges over its shoulders peel off and fall back in.
                self.shepherd_wedges(r);
                r.d = 0.0;
                self.rig_set(r, 4);
            }
            4 => {
                // The hole's lip slumps in, two or three times as it climbs away.
                let t_in = self.rig_in(r).round() as i64;
                if matches!(t_in, 1 | 3 | 5) {
                    self.shepherd_slump(r, t_in);
                }
                // Slowly out of the hole, then faster and faster up and away, paying the climb.
                let v = if r.d <= 0.0 { 1.5 } else { (r.d * 2.0).min(120.0) };
                let climb = self.rig_lift_cost(r.c, v);
                if !self.rig_pay(climb) {
                    return;
                }
                r.d = v;
                r.pos = (r.pos.0 + up.0 * r.d, r.pos.1 + up.1 * r.d);
                if len(r.pos) > self.mother_radius() + GONE_PAST_M {
                    // What is left of the escape (g R a kg) past what it has climbed.
                    let climbed = len(r.pos) - len(r.goal);
                    let rest = self.rig_lift_cost(r.c, len(r.goal) - climbed);
                    if self.rig_pay(rest) {
                        self.shepherd_gone(r);
                    } else {
                        r.pos = (r.pos.0 - up.0 * r.d, r.pos.1 - up.1 * r.d);
                        r.d = 0.0;
                    }
                }
            }
            _ => self.rig_set(r, 1),
        }
    }

    /// The kerf's cells round the ball of radius `rad` at `c0`: the one-block ring round its
    /// lower half, then a one-block wall straight up either side from its equator to the
    /// surface. Each with its place along the U (0-1): down the near wall from the top, round
    /// the bottom, up the far wall (the screen's beams follow the same U).
    fn shepherd_ring(&self, c0: (f64, f64), rad: f64) -> Vec<((i64, i64), f64)> {
        let mut out = Vec::new();
        let k = rad.ceil() as i64 + 5;
        let (cx, cy) = (c0.0.floor() as i64, c0.1.floor() as i64);
        let rr = len(c0).max(1.0);
        let (ux, uy) = (c0.0 / rr, c0.1 / rr);
        let total = (2.0 + std::f64::consts::PI) * rad;
        for dy in -k..=k {
            for dx in -k..=k {
                let c = (cx + dx, cy + dy);
                let (px, py) = (c.0 as f64 + 0.5 - c0.0, c.1 as f64 + 0.5 - c0.1);
                let d = (px * px + py * py).sqrt();
                let down = -(px * ux + py * uy);
                let side = px * -uy + py * ux;
                let at = if down >= 0.0 {
                    if d <= rad || d > rad + 1.0 {
                        continue;
                    }
                    rad + down.atan2(-side) * rad
                } else {
                    let h = -down;
                    if side.abs() <= rad || side.abs() > rad + 1.0 || h > rad + 4.0 {
                        continue;
                    }
                    if side < 0.0 { rad - h.min(rad) } else { total - rad + h.min(rad) }
                };
                out.push((c, (at / total).clamp(0.0, 1.0)));
            }
        }
        out
    }

    /// The kerf's cells the arms have swept up to `upto` (0-1 of each arm's third of the U)
    /// melted to glass, the skin melted paid for; false (none melted) if the store can't.
    fn shepherd_kerf(&mut self, c0: (f64, f64), rad: f64, upto: f64) -> bool {
        let mut todo = Vec::new();
        let mut e = 0.0;
        for (c, at) in self.shepherd_ring(c0, rad) {
            let k = (at * 3.0).fract();
            let k = if at >= 1.0 { 0.0 } else { k };
            if k < upto && self.world.look(c.0, c.1) != Look::GLASS {
                let m = self.world.material(c.0, c.1);
                if m == VACUUM {
                    continue;
                }
                let mat = self.world.planet.mats.get(m);
                if !matches!(mat.state, State::Solid | State::Powder) {
                    continue;
                }
                e += SKIN_PAID_M * mat.density * E_MELT_J_KG / 4.0e6;
                todo.push(c);
            }
        }
        if !self.rig_pay(e) {
            return false;
        }
        for c in todo {
            self.shepherd_glaze(c);
        }
        true
    }

    /// The ball's cells lifted out whole (packed into `pts` to draw).
    fn shepherd_lift(&mut self, r: &mut Rig) {
        let rad = r.a;
        let c0 = cell_of(r.mark);
        let k = rad.ceil() as i64 + 1;
        let mut kg = 0.0;
        r.pts.clear();
        for dy in -k..=k {
            for dx in -k..=k {
                let c = (c0.0 + dx, c0.1 + dy);
                let (px, py) = (c.0 as f64 + 0.5 - r.mark.0, c.1 as f64 + 0.5 - r.mark.1);
                let d = (px * px + py * py).sqrt();
                let m = self.world.material(c.0, c.1);
                if m == VACUUM || self.world.planet.mats.get(m).state == State::Liquid || d > rad {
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
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  shepherd lifted {} cells, {:.0} kg", r.pts.len(), kg);
        }
    }

    /// The snap: the wedges between the ball's upper half and the kerf's walls lifted and let
    /// fall back into the hole, nudged toward its middle.
    fn shepherd_wedges(&mut self, r: &mut Rig) {
        let rad = r.a;
        let c0 = cell_of(r.mark);
        let rr = len(r.mark).max(1.0);
        let (ux, uy) = (r.mark.0 / rr, r.mark.1 / rr);
        let k = rad.ceil() as i64 + 5;
        let mut wedges = Vec::new();
        for dy in -k..=k {
            for dx in -k..=k {
                let c = (c0.0 + dx, c0.1 + dy);
                let (px, py) = (c.0 as f64 + 0.5 - r.mark.0, c.1 as f64 + 0.5 - r.mark.1);
                let d = (px * px + py * py).sqrt();
                let m = self.world.material(c.0, c.1);
                if m == VACUUM || self.world.planet.mats.get(m).state == State::Liquid || d <= rad {
                    continue;
                }
                let down = -(px * ux + py * uy);
                let side = px * -uy + py * ux;
                if down < 0.0 && side.abs() <= rad && -down <= rad + 4.0 && self.world.look(c.0, c.1) != Look::GLASS {
                    wedges.push(c);
                }
            }
        }
        let mut fell = 0.0;
        for clump in wedges.chunks(4) {
            let n = clump.len() as f64;
            let p = clump.iter().fold((0.0, 0.0), |a, c| (a.0 + c.0 as f64 + 0.5, a.1 + c.1 as f64 + 0.5));
            let p = (p.0 / n, p.1 / n);
            let side = (p.0 - r.mark.0) * -uy + (p.1 - r.mark.1) * ux;
            let h = rig_hash(r.seed, clump[0].0, clump[0].1);
            let push = -side.signum() * (0.4 + 0.6 * crate::noise::unit(h));
            fell += self.rig_throw(clump, p, (-uy * push, ux * push));
        }
        r.thrown_kg += fell;
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  shepherd snaps free: {} wedge cells ({fell:.0} kg) fall back in", wedges.len());
        }
    }

    /// The hole's lip giving way (the `n`th second of the climb): a few cells of it, one side
    /// then the other, slump into the hole.
    fn shepherd_slump(&mut self, r: &mut Rig, n: i64) {
        let rad = r.a;
        let c0 = cell_of(r.mark);
        let rr = len(r.mark).max(1.0);
        let (ux, uy) = (r.mark.0 / rr, r.mark.1 / rr);
        let left = n % 2 == 1;
        let ground = self.ground_at(r.mark.1.atan2(r.mark.0), true);
        let k = rad.ceil() as i64 + 7;
        let mut lip = Vec::new();
        for dy in -k..=k {
            for dx in -k..=k {
                let c = (c0.0 + dx, c0.1 + dy);
                let (px, py) = (c.0 as f64 + 0.5 - r.mark.0, c.1 as f64 + 0.5 - r.mark.1);
                let side = px * -uy + py * ux;
                let below = ground - len(mid(c));
                if (side < 0.0) != left || side.abs() <= rad || side.abs() > rad + 3.5 || !(0.0..3.5).contains(&below) {
                    continue;
                }
                if self.world.material(c.0, c.1) == VACUUM || crate::noise::unit(rig_hash(r.seed ^ n as u64, c.0, c.1)) > 0.45 {
                    continue;
                }
                lip.push(c);
            }
        }
        let push = if left { 0.6 } else { -0.6 };
        let kg = self.rig_slump(&lip, (-uy * push, ux * push));
        r.thrown_kg += kg;
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  shepherd: the hole's lip slumps, {} cells", lip.len());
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
