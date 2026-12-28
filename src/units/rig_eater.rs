//! The Eater of Worlds (Benjamin, 28 Dec: "a giant worm, working its way
//! through the earth with a wormhole entrance at its mouth. That then sucks
//! up material and then spits it back out at a wormhole exit for cutters to
//! pick up easily, falling out of the wormhole exit and creating a mound of
//! material."). Lottery only, one tier, once a run.
//!
//! It comes down from the mother swarm over the busiest flock, its exit's
//! holder with it, and bores into the ground there: down at a slant, levelling
//! off at its depth, then along under the ground, wandering (seeded), a few
//! metres a second, never in one frame. Every cell its mouth meets is lifted
//! and comes out of the wormhole exit held in the sky over the flock it came
//! down to, thrown from there in clumps that fall into a mound of loose
//! rubble for the cutters (`rig_throw`: booked cell for cell; nothing is
//! deleted). Cutters in its path are eaten (`rig_harm`). It keeps well away
//! from the core (never deeper than `eater_depth_m`, nor than a third of the
//! way to the core's edge, and never a core cell). When it has bored its
//! length it turns up, breaks the surface and goes back up into the mother
//! swarm.
//!
//! The wormhole is invented, but the kind keeps its own books (the accuracy
//! critic, 28 Dec): what its mouth breaks costs what a cutter would pay
//! (`rig_break_cost`), and raising it from the mouth to the exit pays the
//! climb at the body's pull (`rig_lift_cost`), as the Express does for the
//! same climb. Short of energy it waits where it is.
//!
//! States: 1 boring down and along, 2 turning up to the surface.
//!
//! What the screen gets (RigView): `pos` its mouth, `pts` the path its body
//! lies along (the mouth's places, oldest first, every second), `mark` the
//! exit in the sky, `goal` where it went in, `a` its heading (radians, the
//! world's), `b` cells eaten this second, `c` metres bored, `d` the colour of
//! what it eats (0xRRGGBB, for the rubble in its throat and the exit).

use super::*;

/// The mouth's radius (m): its segments are 24 blocks across.
const MOUTH_R: f64 = 12.0;
/// How much of its path the screen gets (m): its body's length and a bit.
const BODY_M: f64 = 190.0;
/// The exit over the flock (m over the ground).
const EXIT_UP: f64 = 70.0;

impl Sim {
    pub(super) fn eater_step(&mut self, r: &mut Rig) {
        let speed = self.world.tune.get("eater_speed_m_s", 4.0);
        let length = self.world.tune.get("eater_length_m", 700.0);
        let surf_r = len(r.goal).max(1.0);
        let core_r = self.world.planet.core.as_ref().map_or(0.0, |k| k.radius_m);
        let depth = self.world.tune.get("eater_depth_m", 80.0).min((surf_r - core_r) / 3.0).max(MOUTH_R * 2.0);
        let up = |p: (f64, f64)| {
            let l = len(p).max(1.0);
            (p.0 / l, p.1 / l)
        };
        if r.pts.is_empty() {
            // Landed: in at a slant (40 degrees under the ground's level,
            // its own way round), the exit opened over the flock behind it.
            let u = up(r.pos);
            let along = (-u.1 * r.dir, u.0 * r.dir);
            let pitch = -40f64.to_radians();
            let h = (along.0 * pitch.cos() + u.0 * pitch.sin(), along.1 * pitch.cos() + u.1 * pitch.sin());
            r.a = h.1.atan2(h.0);
            r.goal = r.pos;
            let ea = r.pos.1.atan2(r.pos.0) - r.dir * 30.0 / surf_r;
            let eg = self.ground_at(ea, true) + EXIT_UP;
            r.mark = (ea.cos() * eg, ea.sin() * eg);
            r.pts.push(r.pos);
        }
        let u = up(r.pos);
        let along = (-u.1 * r.dir, u.0 * r.dir);
        let rad = len(r.pos);
        let ground = self.ground_at(r.pos.1.atan2(r.pos.0), true);
        let below = ground - rad;
        // Its pitch now (against the ground's level, its own way round).
        let h = (r.a.cos(), r.a.sin());
        let pitch_now = (h.0 * u.0 + h.1 * u.1).atan2(h.0 * along.0 + h.1 * along.1);
        let want = match r.state {
            1 => {
                // Down to its depth, then level, wandering a few degrees
                // either way (seeded, changing every few seconds).
                let k = ((depth - below) / 30.0).clamp(-1.0, 1.0);
                let slot = (self.tick as f64 * self.eco.tick_s / 4.0) as i64;
                let wander = 22f64.to_radians() * (2.0 * crate::noise::unit(rig_hash(r.seed, slot, 0xE7)) - 1.0);
                -40f64.to_radians() * k + wander * (1.0 - k.abs())
            }
            _ => 35f64.to_radians(),
        };
        // (Never deeper than its depth: hard up if it is.)
        let want = if below > depth + 10.0 { want.max(10f64.to_radians()) } else { want };
        let turn = 5f64.to_radians();
        let pitch = pitch_now + (want - pitch_now).clamp(-turn, turn);
        let hd = (along.0 * pitch.cos() + u.0 * pitch.sin(), along.1 * pitch.cos() + u.1 * pitch.sin());
        r.a = hd.1.atan2(hd.0);
        // Forward, a metre at a time, eating what its mouth meets.
        let mut eaten: Vec<(i64, i64)> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let steps = speed.round().max(1.0) as usize;
        let mut harmed = 0;
        let mut at = r.pos;
        for _ in 0..steps {
            at = (at.0 + hd.0, at.1 + hd.1);
            // (Its mouth's disc, where the screen draws its cutterhead.)
            let front = (at.0 + hd.0, at.1 + hd.1);
            let c0 = cell_of(front);
            let n = MOUTH_R.ceil() as i64;
            for dy in -n..=n {
                for dx in -n..=n {
                    let c = (c0.0 + dx, c0.1 + dy);
                    let p = mid(c);
                    let (ox, oy) = (p.0 - front.0, p.1 - front.1);
                    if ox * ox + oy * oy > MOUTH_R * MOUTH_R || !seen.insert(c) {
                        continue;
                    }
                    if self.world.planet.core.as_ref().is_some_and(|k| k.holds(c.0, c.1)) {
                        continue;
                    }
                    let m = self.world.material(c.0, c.1);
                    if m == VACUUM || self.world.planet.mats.get(m).state == State::Liquid {
                        continue;
                    }
                    eaten.push(c);
                }
            }
        }
        // It pays for the rock it breaks and for raising it to the exit, or waits.
        let exit_r = len(r.mark);
        let mut e = self.rig_break_cost(&eaten);
        for c in &eaten {
            let m = self.world.material(c.0, c.1);
            e += self.rig_lift_cost(self.world.planet.mats.get(m).density, exit_r - len(mid(*c)));
        }
        if !self.rig_pay(e) {
            r.b = 0.0;
            if std::env::var_os("DFT_RIGDBG").is_some() {
                eprintln!("  eater waits: {e:.0} E to eat {} cells, {:.0} in the store", eaten.len(), self.energy);
            }
            return;
        }
        r.pos = at;
        // The colour of what it eats (a few of its cells), for the screen.
        if !eaten.is_empty() {
            let mut sum = [0.0f64; 3];
            let n = eaten.len().min(24);
            for j in 0..n {
                let c = eaten[j * eaten.len() / n];
                let rgb = crate::render::colour(&self.world.planet, self.world.material(c.0, c.1), c.0, c.1);
                for q in 0..3 {
                    sum[q] += rgb[q] as f64;
                }
            }
            r.d = (((sum[0] / n as f64) as u32) << 16 | ((sum[1] / n as f64) as u32) << 8 | (sum[2] / n as f64) as u32) as f64;
        }
        // Craft in its path, eaten.
        harmed += self.rig_harm(r.pos, MOUTH_R + 4.0, 40);
        r.harmed += harmed;
        // The exit drifts over the flock (its holder sweeping it up to 45 m
        // either way, seeded, never periodic), held EXIT_UP over whatever is
        // under it, the mound too, so it spreads a ridge and is never buried.
        let ga = r.goal.1.atan2(r.goal.0);
        let tk = self.tick as f64 * self.eco.tick_s / 6.0;
        let (k0, kf) = (tk.floor() as i64, tk.fract());
        let w0 = 2.0 * crate::noise::unit(rig_hash(r.seed, k0, 0xE8)) - 1.0;
        let w1 = 2.0 * crate::noise::unit(rig_hash(r.seed, k0 + 1, 0xE8)) - 1.0;
        let sm = kf * kf * (3.0 - 2.0 * kf);
        let ea = ga - r.dir * (30.0 + 45.0 * (w0 + (w1 - w0) * sm)) / surf_r;
        let eg = self.ground_at(ea, true) + EXIT_UP;
        r.mark = (ea.cos() * eg, ea.sin() * eg);
        // Out of the exit: clumps of eight, falling in a ragged waterfall at least a third of the
        // hole's 30 m across (the cinematic critic: a 3-4 m trickle), spread wide enough that
        // the mound's flanks stay low (the accuracy critic: its feeding flank stood at 50 degrees).
        let eu = up(r.mark);
        let es = (-eu.1, eu.0);
        let pour = crate::spectacle::factor(|k, d| self.world.tune.get(k, d), crate::spectacle::Part::EaterPour);
        for (j, clump) in eaten.chunks(8).enumerate() {
            let hh = rig_hash(r.seed, self.tick as i64, 0x90 + j as i64);
            let side = (crate::noise::unit(hh) - 0.5) * 16.0 * pour;
            let down = 1.0 + 3.0 * crate::noise::unit(hh ^ 0x5);
            let from = (r.mark.0 + es.0 * (crate::noise::unit(hh ^ 0x9) - 0.5) * 12.0, r.mark.1 + es.1 * (crate::noise::unit(hh ^ 0x9) - 0.5) * 12.0);
            let vel = (es.0 * side - eu.0 * down, es.1 * side - eu.1 * down);
            let kg = self.rig_throw(clump, from, vel);
            r.thrown_kg += kg;
            r.worked_kg += kg;
        }
        r.b = eaten.len() as f64;
        r.c += steps as f64;
        r.pts.push(r.pos);
        // (The body's length of path, and no more.)
        let keep = (BODY_M / speed.max(0.5)).ceil() as usize + 2;
        if r.pts.len() > keep {
            let cut = r.pts.len() - keep;
            r.pts.drain(..cut);
        }
        if std::env::var_os("DFT_RIGDBG").is_some() {
            eprintln!("  eater below {below:.1} depth {depth:.0} pitch {:.0} ate {} harmed {harmed} exit {:.1},{:.1}", pitch.to_degrees(), eaten.len(), r.mark.0, r.mark.1);
        }
        match r.state {
            1 if r.c >= length => self.rig_set(r, 2),
            // Out of the ground: back up into the mother swarm.
            2 if len(r.pos) > self.ground_at(r.pos.1.atan2(r.pos.0), true) + 4.0 => r.done = true,
            _ => {}
        }
    }
}
