//! The mother swarm caught in a blast (Benjamin, 13 Dec: "if a blast or
//! something else engulfs the mother swarm too much, it can get immolated
//! and lose part of itself. if any stored material is lost in the way of
//! any matter-carrying ships or facilities, have it get destroyed, fall
//! apart, and distribute it's material on the ground below. The swarm
//! should then recoalesce, thinning itself a bit to re-establish coverage.")
//!
//! A blast's fireball engulfing part of the band burns that share of it:
//! the cutters resting there are wrecked (their scrap falls), and that
//! share of its own body is lost (it keeps its reach, thinner, until growth
//! makes it good: `Mother::lost_kg`). Its air blast tears apart the storage
//! drones over a wider stretch (where its overpressure reaches
//! STORAGE_WRECK_KPA, at least the fireball): the stockpile they held falls
//! to the ground below as whole cells of what the swarm has brought up. The
//! band is taken as holding its stockpile evenly along it.
//!
//! Nothing is lost in the air (accuracy critic, 13 Dec): the band's burnt
//! share falls as cutter scrap, and only whole cells leave the stockpile. A
//! few hundred tumble down as bodies; the rest land when they would have
//! reached the ground under the body's own pull (`Falling`, saved), so the
//! ground under the band isn't covered the moment the blast goes off.

use super::*;

/// Of what falls in a strike, this many cells tumble down as bodies (the
/// screen's bodies are few: bodies::MAX_LOOSE); the rest fall unseen and
/// land at their time.
const TUMBLE_MOST: usize = 200;
/// The mother swarm's burnt body falls packed (materials::PACK cells' mass
/// in one cell) when it would make more cells than this.
const PACK_ABOVE: usize = 4_096;
/// Past this many unseen falls in one strike, they are worked out in
/// clumps: each clump's cells fall together and land side by side, so the
/// falls worked out stay about this many.
const FALLS_MOST: usize = 16_384;
/// Unseen falls (clumps) worked out a tick at most; the rest wait for the
/// next ticks (Benjamin, 15 Dec: "If the user can't predict the velocity or
/// trajectory of an object within a chaotic system, its generation and
/// movement can be pushed to another frame to maintain frame time"). They
/// start in the fireball, out of sight, and land seconds later.
const FALLS_A_TICK: usize = 2_048;
/// Cells landed from the falling queue a tick at most (the rest wait).
const LAND_A_TICK: usize = 2_000;
/// A body with no air: what its flash burns (J/m2; 5 kJ/cm2, about what the
/// edge of a fireball in air gets).
const FLASH_BURN_J_M2: f64 = 5.0e7;

/// The band sampled at this many points along it to find what a blast
/// reaches.
const SAMPLES: usize = 512;

/// A strike on the mother swarm, for the screen: where the blast was, how
/// far it tore storage apart and burnt the band, and when.
#[derive(Debug, Clone, Copy)]
pub struct MotherStrike {
    pub at: (f64, f64),
    pub wreck_m: f64,
    pub burn_m: f64,
    pub t: f64,
}

/// A cell of swarm matter (fallen stockpile, burnt band) falling to the
/// ground: it lands at tick `land`, on the ground under `at`.
#[derive(Debug, Clone, Copy)]
pub struct Falling {
    pub land: u64,
    pub at: (f64, f64),
    pub mat: crate::materials::MatId,
}

/// The cells falling, filed by the tick each lands (see `DueQueue`).
pub type FallingQueue = crate::dueq::DueQueue<Falling>;

/// A strike's unseen falls still to be worked out (`FALLS_A_TICK` clumps a
/// tick): `cells` in clumps of `k`, the first clump the strike's piece
/// number `next`; from along `from`, flung from a blast at `at`, set off at
/// tick `tick0`.
#[derive(Debug, Clone)]
pub struct FallJob {
    pub cells: Vec<crate::materials::MatId>,
    pub from: Vec<(f64, f64)>,
    pub at: (f64, f64),
    pub salt: u64,
    pub tick0: u64,
    pub k: usize,
    pub next: usize,
}

/// Piece `k` of a strike: where it starts, how fast, the body's pull there,
/// and its distance from the middle.
fn fall_start(w: &crate::world::World, from: &[(f64, f64)], at: (f64, f64), salt: u64, k: usize) -> ((f64, f64), (f64, f64), f64, f64) {
    let h = hash(salt, k as i64, 7, 0x5B22);
    let p = from[(crate::noise::unit(h) * from.len() as f64) as usize % from.len()];
    let p = (p.0 + (crate::noise::unit(h ^ 0x11) - 0.5) * 30.0, p.1 + (crate::noise::unit(h ^ 0x22) - 0.5) * 30.0);
    // Down, and out from the blast.
    let l = p.0.hypot(p.1).max(1.0);
    let (ox, oy) = (p.0 - at.0, p.1 - at.1);
    let ol = ox.hypot(oy).max(1.0);
    let s = 10.0 + 25.0 * crate::noise::unit(h ^ 0x33);
    let v = (-p.0 / l * 15.0 + ox / ol * s, -p.1 / l * 15.0 + oy / ol * s);
    // (Never near the body's escape speed: on a small body it all
    // flew off into space rather than falling below.)
    let g = {
        let q = crate::bodies::pull(&w.planet, p.0, p.1);
        q.0.hypot(q.1)
    };
    let most = 0.4 * (2.0 * g * l).sqrt();
    let vs = v.0.hypot(v.1).max(1e-6);
    let v = if vs > most { (v.0 * most / vs, v.1 * most / vs) } else { v };
    (p, v, g, l)
}

impl crate::dueq::Due for Falling {
    fn due(&self) -> u64 {
        self.land
    }
}

impl Sim {
    /// A blast of `kt` at `at`: its fireball reaching `fire_m`, its air
    /// blast tearing storage apart out to `wreck_m` (where its overpressure
    /// reaches STORAGE_WRECK_KPA). On a body with no air (no fireball, no
    /// air blast), its flash burns where its X-rays bring FLASH_BURN_J_M2
    /// (0.7 of the yield spread over a sphere: the reach grows as the square
    /// root of the yield, about 680 m for 100 kt; accuracy critic, 13 Dec),
    /// and tears apart only what it burns (nothing carries a blast there).
    pub(super) fn mother_struck(&mut self, at: (f64, f64), fire_m: f64, wreck_m: f64, kt: f64) {
        let (centre, half, r) = (self.mother.centre, self.mother.half, self.mother.radius);
        if half <= 0.0 || r <= 0.0 {
            return;
        }
        let (burn, wreck) = if self.has_air() {
            let burn = fire_m * 1.15;
            (burn, burn.max(wreck_m))
        } else {
            let w = kt.max(0.0) * 4.184e12;
            let burn = (0.7 * w / (4.0 * std::f64::consts::PI * FLASH_BURN_J_M2)).sqrt();
            (burn, burn)
        };
        if wreck < 1.0 {
            return;
        }
        // (Far off the band: nothing to do.)
        let ra = at.0.hypot(at.1);
        if (ra - r).abs() > wreck {
            return;
        }
        let mut burnt: Vec<(f64, f64)> = Vec::new();
        let mut torn: Vec<(f64, f64)> = Vec::new();
        for k in 0..SAMPLES {
            let a = centre - half + 2.0 * half * (k as f64 + 0.5) / SAMPLES as f64;
            let p = (r * a.cos(), r * a.sin());
            let d = (p.0 - at.0).hypot(p.1 - at.1);
            if d < burn {
                burnt.push(p);
            }
            if d < wreck {
                torn.push(p);
            }
        }
        if torn.is_empty() {
            return;
        }
        let (fb, fw) = (burnt.len() as f64 / SAMPLES as f64, torn.len() as f64 / SAMPLES as f64);
        let salt = hash(self.tick, at.0 as i64, at.1 as i64, 0x1A40);
        // The cutters resting where it burns: wrecked, their scrap falling.
        let mut killed = 0u64;
        let mut self_fell = 0.0;
        if !burnt.is_empty() {
            let want = (self.parked.len() as f64 * fb).round() as usize;
            let mut ids: Vec<u32> = self.parked.iter().copied().filter(|&id| self.drones[id as usize].alive).collect();
            // (Which ones: by hash, the same in any run.)
            ids.sort_unstable_by_key(|&id| hash(salt, id as i64, 0, 1));
            ids.truncate(want);
            for (k, id) in ids.into_iter().enumerate() {
                let p = burnt[k % burnt.len()];
                self.wreck_drone(id, p, (0.0, 0.0));
                killed += 1;
            }
            // Its own body there: lost, its reach kept; it falls as cutter
            // scrap (whole cells; less than a cell stays in it).
            // Past PACK_ABOVE cells it falls packed, PACK cells' mass in each
            // (Benjamin, 15 Dec: "reduce the fallout to a manageable number
            // of pieces, and then drop those pieces (while overloading them
            // with mass) so they can be picked back up"), hidden in the
            // fireball that burns it; what doesn't make a packed cell falls
            // as plain scrap.
            if let Ok(scrap) = self.world.planet.mats.id("drone-scrap") {
                let dens = self.world.planet.mats.get(scrap).density.max(1.0);
                let kg = self.mother.grown_kg * fb;
                let n = (kg / dens).floor().max(0.0) as usize;
                let packed = self.world.planet.mats.id(crate::materials::PACKED_SCRAP).ok().filter(|_| n > PACK_ABOVE);
                let mut cells = Vec::new();
                let mut lost = 0.0;
                if let Some(p) = packed {
                    let pd = self.world.planet.mats.get(p).density;
                    let np = (kg / pd).floor() as usize;
                    cells.extend(std::iter::repeat_n(p, np));
                    lost += np as f64 * pd;
                }
                let nr = ((kg - lost) / dens).floor().max(0.0) as usize;
                cells.extend(std::iter::repeat_n(scrap, nr));
                lost += nr as f64 * dens;
                self.mother.grown_kg -= lost;
                self.mother.lost_kg += lost;
                self.mother_harm[3] += lost;
                self_fell = lost;
                self.let_fall(cells, &burnt, at, salt ^ 0xB0D7);
            }
        }
        // The storage it tore apart: the stockpile there falls.
        let fell = self.spill_stock(fw, &torn, at, salt);
        self.mother_harm[0] += 1.0;
        self.mother_harm[1] += killed as f64;
        self.mother_strikes.push(MotherStrike { at, wreck_m: wreck, burn_m: burn, t: self.time() });
        let msg = format!(
            "a blast engulfs the mother swarm: {:.0}% burnt, {:.0}% of its storage torn apart, {killed} resting cutters lost, {:.0} t of the stockpile and {:.0} t of itself fall",
            fb * 100.0,
            fw * 100.0,
            fell / 1000.0,
            self_fell / 1000.0
        );
        eprintln!("{msg}");
        self.director_log_push(msg);
    }

    /// A share `f` of the stockpile, held where `torn` is, falls apart: whole
    /// cells of what the swarm has brought up (as it was brought), flung down
    /// and out from the blast at `at`. Only what makes whole cells leaves the
    /// stockpile. Returns the kg that fell.
    fn spill_stock(&mut self, f: f64, torn: &[(f64, f64)], at: (f64, f64), salt: u64) -> f64 {
        let total = self.stock.total();
        let want = total * f;
        if want <= 0.0 || torn.is_empty() {
            return 0.0;
        }
        let all: f64 = self.collected_mats.iter().sum();
        let mut cells: Vec<crate::materials::MatId> = Vec::new();
        let mut fell = 0.0;
        if all > 0.0 {
            for m in 0..self.collected_mats.len() {
                let share = want * self.collected_mats[m] / all;
                let dens = self.world.planet.mats.get(m as crate::materials::MatId).density.max(1.0);
                let n = (share / dens).floor() as usize;
                fell += n as f64 * dens;
                cells.extend(std::iter::repeat_n(m as crate::materials::MatId, n));
            }
        }
        if fell <= 0.0 {
            return 0.0;
        }
        let g = (fell / total).min(1.0);
        for i in 0..self.stock.kg.len() {
            self.stock.kg[i] *= 1.0 - g;
            self.stock.refined[i] *= 1.0 - g;
        }
        self.mother_harm[2] += fell;
        self.let_fall(cells, torn, at, salt);
        fell
    }

    /// `cells` of swarm matter fall from along `from` (mixed, spread over
    /// it), flung down and out from a blast at `at`: the first TUMBLE_MOST
    /// as bodies (in sight; out of sight set down at once), the rest landing
    /// on the ground below when they would reach it.
    pub(super) fn let_fall(&mut self, mut cells: Vec<crate::materials::MatId>, from: &[(f64, f64)], at: (f64, f64), salt: u64) {
        let n = cells.len();
        if n == 0 || from.is_empty() {
            return;
        }
        for i in (1..n).rev() {
            let j = (crate::noise::unit(hash(salt, i as i64, n as i64, 0x5B21)) * (i + 1) as f64) as usize;
            cells.swap(i, j.min(i));
        }
        // The first TUMBLE_MOST tumble as bodies, one after another (each
        // may change the ground).
        let tumble = n.min(TUMBLE_MOST);
        for (k, &m) in cells[..tumble].iter().enumerate() {
            let (p, v, _, _) = fall_start(&self.world, from, at, salt, k);
            if let Some(c) = self.bodies.fling(&mut self.world, p, m, v) {
                self.scrap_landed(c);
            }
        }
        // The rest only fall, each worked out from the ground as it stands
        // then, FALLS_A_TICK a tick from this one on (`work_falls`). (All
        // in one step, a 1 Mt blast under the mother swarm held it 700 ms
        // walking 180,000 pieces down to the ground one after another;
        // side by side, then packed and clumped, 17 ms; code review, 14-15
        // Dec.) Past FALLS_MOST, in clumps of `k` cells falling together
        // (Benjamin, 15 Dec: "reduce the fallout to a manageable number of
        // pieces"): the cells are mixed already, so a clump is mixed too.
        if n > tumble {
            let k = (n - tumble).div_ceil(FALLS_MOST).max(1);
            cells.drain(..tumble);
            self.fall_jobs.push(FallJob { cells, from: from.to_vec(), at, salt, tick0: self.tick, k, next: tumble });
        }
    }

    /// Up to FALLS_A_TICK of the strikes' falls waiting are worked out:
    /// side by side, kept in order, so the same on any number of cores.
    /// Each lands when it would have, counted from its strike (or now, if
    /// that has passed).
    fn work_falls(&mut self) {
        let mut budget = FALLS_A_TICK;
        let mut jobs = std::mem::take(&mut self.fall_jobs);
        let tick_s = self.eco.tick_s.max(1e-9);
        while budget > 0 && !jobs.is_empty() {
            let job = &mut jobs[0];
            let c = job.cells.len().div_ceil(job.k).min(budget);
            let take = (c * job.k).min(job.cells.len());
            let w = &self.world;
            let (from, at, salt, tick0, next) = (&job.from[..], job.at, job.salt, job.tick0, job.next);
            let rest: Vec<Falling> = {
                use rayon::prelude::*;
                job.cells[..take]
                    .par_chunks(job.k)
                    .enumerate()
                    .with_min_len(64)
                    .flat_map_iter(|(i, ms)| {
                        let (p, v, g, l) = fall_start(w, from, at, salt, next + i);
                        // Its fall: from its height over the ground below, starting at
                        // its speed down, under the body's pull; drifting on sideways.
                        let c = crate::bodies::ground_below(w, p.0, p.1);
                        let hgt = (c.0 as f64 + 0.5 - p.0).hypot(c.1 as f64 + 0.5 - p.1);
                        let down = (v.0 * -p.0 + v.1 * -p.1) / l;
                        let side = (v.0 * -p.1 + v.1 * p.0) / l;
                        let g = g.max(1e-4);
                        let t = (-down + (down * down + 2.0 * g * hgt).max(0.0).sqrt()) / g;
                        let drift = (side * t).clamp(-300.0, 300.0);
                        let land = (p.0 - p.1 / l * drift, p.1 + p.0 / l * drift);
                        let due = tick0 + (t / tick_s).ceil() as u64;
                        ms.iter().map(move |&m| Falling { land: due, at: land, mat: m })
                    })
                    .collect()
            };
            job.cells.drain(..take);
            job.next += c;
            budget -= c;
            if job.cells.is_empty() {
                jobs.remove(0);
            }
            self.falling.extend(rest);
        }
        // (Strikes set off while these were worked out go after them.)
        jobs.append(&mut self.fall_jobs);
        self.fall_jobs = jobs;
    }

    /// Each tick: what has fallen this far lands (LAND_A_TICK at most).
    pub(super) fn land_falling(&mut self) {
        self.work_falls();
        let mut k = 0;
        while k < LAND_A_TICK {
            let Some(f) = self.falling.pop_due(self.tick) else { break };
            if let Some(c) = self.bodies.set_down_below(&mut self.world, f.at, f.mat) {
                self.scrap_landed(c);
            }
            k += 1;
        }
    }

    /// The falling cells, saved (version 20).
    pub(super) fn write_falling(&self, o: &mut crate::save::W) {
        o.u64(self.falling.len() as u64);
        for f in self.falling.iter() {
            o.u64(f.land);
            o.f64(f.at.0);
            o.f64(f.at.1);
            o.u64(f.mat as u64);
        }
    }

    pub(super) fn read_falling(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        let n = r.u64()? as usize;
        let mut q = FallingQueue::default();
        for _ in 0..n {
            let land = r.u64()?;
            let at = (r.f64()?, r.f64()?);
            let mat = r.u64()? as crate::materials::MatId;
            q.push(Falling { land, at, mat });
        }
        self.falling = q;
        Ok(())
    }

    /// The strikes' falls still to work out, saved (version 21).
    pub(super) fn write_fall_jobs(&self, o: &mut crate::save::W) {
        o.u64(self.fall_jobs.len() as u64);
        for j in &self.fall_jobs {
            o.u64(j.cells.len() as u64);
            for &m in &j.cells {
                o.u16(m as u16);
            }
            o.u64(j.from.len() as u64);
            for p in &j.from {
                o.f64(p.0);
                o.f64(p.1);
            }
            o.f64(j.at.0);
            o.f64(j.at.1);
            o.u64(j.salt);
            o.u64(j.tick0);
            o.u64(j.k as u64);
            o.u64(j.next as u64);
        }
    }

    pub(super) fn read_fall_jobs(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        let n = r.u64()? as usize;
        let mats = self.world.planet.mats.len();
        let mut jobs = Vec::new();
        for _ in 0..n {
            let nc = r.u64()? as usize;
            let mut cells = Vec::new();
            for _ in 0..nc {
                let m = r.u16()? as usize;
                if m >= mats {
                    return Err(format!("a falling cell of material {m}, of {mats}"));
                }
                cells.push(m as crate::materials::MatId);
            }
            let nf = r.u64()? as usize;
            let mut from = Vec::new();
            for _ in 0..nf {
                from.push((r.f64()?, r.f64()?));
            }
            let at = (r.f64()?, r.f64()?);
            let (salt, tick0, k, next) = (r.u64()?, r.u64()?, r.u64()? as usize, r.u64()? as usize);
            if k == 0 || (from.is_empty() && !cells.is_empty()) {
                return Err("a strike's falls without a clump size or a start".into());
            }
            jobs.push(FallJob { cells, from, at, salt, tick0, k, next });
        }
        self.fall_jobs = jobs;
        Ok(())
    }

    /// Cells of strikes' falls not yet worked out (`FallJob`).
    pub fn falls_pending(&self) -> usize {
        self.fall_jobs.iter().map(|j| j.cells.len()).sum()
    }

    /// Kg of swarm matter still falling, by material (for the books).
    pub fn falling_kg(&self) -> Vec<f64> {
        let mut v = vec![0.0; self.world.planet.mats.len()];
        let jobs = self.fall_jobs.iter().flat_map(|j| j.cells.iter().copied());
        for m in self.falling.iter().map(|f| f.mat).chain(jobs) {
            if let Some(x) = v.get_mut(m as usize) {
                *x += self.world.planet.mats.get(m).density;
            }
        }
        v
    }

    /// Strikes on the mother swarm since the last call (for the screen).
    pub fn take_mother_strikes(&mut self) -> Vec<MotherStrike> {
        std::mem::take(&mut self.mother_strikes)
    }
}
