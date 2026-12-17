//! The Accumulator: the swarm's energy converter.
//!
//! Benjamin, 15 Dec 2026: "a drone called an "Accumulator" that sits low to
//! the ground on four legs and slowly migrates across the surface of a
//! planet. One is included and dropped for free with the initial swarm ...
//! It is our main energy converter. Couriers run material from the swarm
//! above into it, where it converts matter to energy ... This will cost mass
//! (starting with the most efficient elements to burn or use in abundance)
//! and give energy. This way, the swarm only consumes energy and the
//! accumulator produces it"; "the accumulator's spare energy is
//! containerized in some form and hauled back to the swarm for storage in
//! energy storage ships."
//!
//! The loop: couriers carry fuel down from the stockpile (with the oxygen it
//! burns in, for the furnace) into its hopper; it burns the hopper into its
//! own buffer of charge; its spare charge is packed into cells that couriers
//! carry up to the energy storage ships (the reserve). Nothing is burnt while
//! its buffer is full and no cells go up while the ships are full, so no mass
//! is wasted. What it burns leaves as exhaust (booked, drawn as its stacks'
//! smoke).
//!
//! Its devices (`[[accumulator.device]]`, up to its tier): the furnace burns
//! an element at its oxide's real formation energy (the element table), on
//! the game's scale `per_mj`; fission and fusion take their fuels; the
//! antimatter tier makes nothing itself (annihilation only gives back what
//! making antimatter took: the accuracy critic, 15 Dec) but packs charge
//! into antimatter cells, far more to a courier; the black hole takes any
//! matter.
//!
//! It walks in strides (the performance critic, 15 Dec: "strides, not
//! slides"): one foot at a time, diagonal pairs, the body moving a quarter
//! stride with each, the ground sampled once where the foot lands (solid
//! ground: not plants, not loose rubble), and no step up or down steeper
//! than `slope_deg`. It meanders under the mother swarm, grazing at each
//! goal. It arrives at landfall lowered from the mother swarm.

use super::*;

/// A courier trip to or from an accumulator: fuel down (kg, of element `el`,
/// its energy `e`), or a charged cell up (E). Times in ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccTrip {
    pub up: bool,
    pub start: u64,
    pub arrive: u64,
    pub kg: f64,
    pub e: f64,
    pub el: u16,
}

/// A stride under way: foot `leg` swings from `from` to `to` (directions),
/// the body from `body_from` to `body_to`, between ticks `start` and `end`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stride {
    pub leg: u8,
    pub from: f64,
    pub to: f64,
    pub to_r: f64,
    pub body_from: f64,
    pub body_to: f64,
    pub start: u64,
    pub end: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Accumulator {
    pub id: u32,
    /// Where its body is (direction, radians as atan2) and its feet's
    /// directions and ground radii (rear to front).
    pub a: f64,
    pub foot_a: [f64; 4],
    pub foot_r: [f64; 4],
    /// The stride under way, and the next foot to move.
    pub stride: Option<Stride>,
    pub next_leg: u8,
    /// Where it is walking to (direction), and how far it has walked (m).
    pub goal_a: f64,
    pub walked: f64,
    /// It grazes at a goal until this tick.
    pub pause_until: u64,
    /// When it was let go from the mother swarm and when it lands (ticks).
    pub dropped: u64,
    pub landed: u64,
    /// Its hopper: kg (fuel and oxygen), the energy they will give (E), and
    /// the element burning (for drawing).
    pub hopper_kg: f64,
    pub hopper_e: f64,
    pub hopper_el: u16,
    /// Charge in its own buffer (E).
    pub charge: f64,
    /// Its device tier (0 the furnace).
    pub tier: u8,
    /// Burning now (for drawing).
    pub burning: bool,
    pub next_down: u64,
    pub next_up: u64,
    /// When it last worked (it works once a game second).
    pub last: u64,
    pub trips: Vec<AccTrip>,
}

/// Its feet in the order they step walking toward growing angle (`dir` > 0)
/// or the other way: diagonal pairs, leading with the foot at the front of
/// its way (feet rear to front along its length: 0 and 2 the near side, 1
/// and 3 the far). The game and the machine viewer walk it by this.
pub fn stride_order(dir: f64) -> [u8; 4] {
    if dir > 0.0 { [3, 0, 2, 1] } else { [0, 3, 1, 2] }
}

/// How long a stride takes (s): the body moves a quarter stride with each.
pub fn stride_s(spec: &crate::economy::AccumulatorSpec) -> f64 {
    (spec.step_m / 4.0) / spec.walk_mps.max(0.01)
}

/// Its feet's directions planted round its middle `a` on ground of radius
/// `g`: wide, past its hips (a strider's splay).
pub fn feet_round(spec: &crate::economy::AccumulatorSpec, a: f64, g: f64) -> [f64; 4] {
    let half = spec.length_m * spec.splay / g.max(1.0);
    [a - half, a - half / 3.0, a + half / 3.0, a + half]
}

/// It walking without a stop on flat ground of radius `r0` from `a0`, toward
/// growing angle if `dir` > 0, at `t` s: its middle, its feet and the stride
/// under way, as `AccView` holds them. The machine viewer's walk, by the same
/// rules the simulation's (`acc_walk`) walks by.
pub fn walk_on_flat(spec: &crate::economy::AccumulatorSpec, a0: f64, r0: f64, dir: f64, t: f64) -> (f64, [f64; 4], (u8, f64, f64, f64, f64, f64, f64, f64)) {
    let ss = stride_s(spec);
    let order = stride_order(dir);
    let step = dir.signum() * spec.step_m / r0;
    let k = (t / ss).floor().max(0.0) as usize;
    let mut foot_a = feet_round(spec, a0, r0);
    let mut body = a0;
    // (Whole cycles of four strides move every foot and the body one step.)
    let cycles = k / 4;
    for f in foot_a.iter_mut() {
        *f += step * cycles as f64;
    }
    body += step * cycles as f64;
    for j in 0..k % 4 {
        foot_a[order[j] as usize] += step;
        body += step / 4.0;
    }
    let leg = order[k % 4];
    let from = foot_a[leg as usize];
    let t0 = k as f64 * ss;
    (body, foot_a, (leg, from, from + step, r0, body, body + step / 4.0, t0, t0 + ss))
}

/// An accumulator as the screen needs it.
#[derive(Debug, Clone, PartialEq)]
pub struct AccView {
    pub id: u32,
    pub a: f64,
    pub foot_a: [f64; 4],
    pub foot_r: [f64; 4],
    /// The stride under way: (leg, foot from, to, to's radius, body from,
    /// body to, start s, end s).
    pub stride: Option<(u8, f64, f64, f64, f64, f64, f64, f64)>,
    pub walked: f64,
    pub tier: u8,
    pub burning: bool,
    /// Hopper and buffer fill (0 to 1), and the element burning.
    pub hopper: f32,
    pub charge: f32,
    pub el: u16,
    /// Trips under way: (up?, start, arrive) in game seconds, and the
    /// element carried down.
    pub trips: Vec<(bool, f64, f64, u16)>,
    /// The mother swarm's radius (where couriers come from), and when it was
    /// dropped and lands (game seconds).
    pub mother_r: f64,
    pub dropped: f64,
    pub landed: f64,
    /// Which way it faces: +1 toward growing angle, -1 the other.
    pub facing: f32,
}

/// What a kg of element `el` gives in device `d` (E), and the oxygen it
/// burns in (kg per kg).
fn device_yield(d: &crate::economy::AccDevice, el: &crate::elements::Element) -> (f64, f64) {
    if d.never.iter().any(|s| s == &el.symbol) {
        return (0.0, 0.0);
    }
    if let Some(&e) = d.fuels.get(el.symbol.as_str()) {
        return (e, 0.0);
    }
    if d.per_mj > 0.0 && !el.oxide.is_empty() && el.oxide_kj < 0.0 && el.symbol != "O" {
        // Oxygen atoms per atom of the element (its valence over 2), its
        // oxide's formation energy a mole of oxygen: MJ per kg.
        let o_per = (el.valence.max(1) as f64) / 2.0;
        let mj_per_kg = o_per * -el.oxide_kj / el.mass.max(1e-9);
        let o_kg = o_per * 15.999 / el.mass.max(1e-9);
        return (mj_per_kg * d.per_mj, o_kg);
    }
    (d.any, 0.0)
}

impl Sim {
    /// The best energy a kg of element `i` gives at device tier `tier`, and
    /// the oxygen it takes (kg per kg).
    pub(crate) fn fuel_yield(&self, i: usize, tier: u8) -> (f64, f64) {
        let el = &self.world.planet.mats.elements.list[i];
        let mut best = (0.0f64, 0.0f64);
        for (t, d) in self.eco.accumulator.device.iter().enumerate() {
            if t > tier as usize {
                break;
            }
            let y = device_yield(d, el);
            if y.0 > best.0 {
                best = y;
            }
        }
        best
    }

    /// The device at `tier` (its burn and cell multipliers).
    fn device_at(&self, tier: u8) -> Option<&crate::economy::AccDevice> {
        self.eco.accumulator.device.get(tier as usize)
    }

    /// A delivery just unloaded into the stockpile (`before` it, by
    /// element): while the accumulators' fuel bunker has room, `fuel_share`
    /// of it goes there first, paid for in mass. (The factory spends every
    /// kilogram as it comes; with no fuel set aside the accumulator starved
    /// and the swarm with it: energy first.)
    pub(crate) fn tithe_fuel(&mut self, before: &[f64]) {
        if crate::flag!("DFT_ACCDBG") {
            let got: f64 = self.stock.kg.iter().zip(before).map(|(a, b)| (a - b).max(0.0)).sum();
            eprintln!("tithe: delivered {got:.0} kg into stock, mass {:.0}, accumulators {}", self.mass, self.accumulators.len());
        }
        let spec = &self.eco.accumulator;
        if !spec.enabled || self.accumulators.is_empty() {
            return;
        }
        if self.fuel_bunker.len() != self.stock.kg.len() {
            self.fuel_bunker.resize(self.stock.kg.len(), 0.0);
        }
        let room = (spec.bunker_kg - self.fuel_bunker.iter().sum::<f64>()).max(0.0);
        if room <= 0.0 {
            return;
        }
        let got: Vec<f64> = self.stock.kg.iter().zip(before).map(|(a, b)| (a - b).max(0.0)).collect();
        let total: f64 = got.iter().sum();
        if total <= 0.0 {
            return;
        }
        let k = (spec.fuel_share * total).min(room).min(self.mass.max(0.0)) / total;
        if k <= 0.0 {
            return;
        }
        let take: Vec<f64> = got.iter().map(|g| g * k).collect();
        let moved = self.stock.take_raw_first(&take);
        for (b, t) in self.fuel_bunker.iter_mut().zip(&take) {
            *b += t;
        }
        self.mass -= moved;
        self.spent_mass += moved;
        self.stock_spent += moved;
        self.acc_fuel_kg += moved;
    }

    /// The best fuel the bunker has for a courier load of `load` kg at
    /// `tier`: energy per kg of the load (fuel and its oxygen) times what
    /// there is to the `abundance_exp`. (element, fuel kg, oxygen kg, E).
    fn best_fuel(&self, tier: u8, load: f64) -> Option<(usize, f64, f64, f64)> {
        let spec = &self.eco.accumulator;
        let o = self.world.planet.mats.elements.index("O");
        let free = |i: usize| -> f64 { self.fuel_bunker.get(i).copied().unwrap_or(0.0) };
        let mut best: Option<(usize, f64, f64, f64, f64)> = None;
        for i in 0..self.fuel_bunker.len() {
            let (e, o_per) = self.fuel_yield(i, tier);
            if e <= 0.0 {
                continue;
            }
            let fuel = load / (1.0 + o_per);
            let oxy = fuel * o_per;
            if free(i) < fuel {
                continue;
            }
            if oxy > 0.0 && o.is_none_or(|oi| free(oi) < oxy) {
                continue;
            }
            let per_load = e * fuel / load;
            let score = per_load * free(i).max(1.0).powf(spec.abundance_exp);
            if best.is_none_or(|b| score > b.4) {
                best = Some((i, fuel, oxy, e * fuel, score));
            }
        }
        best.map(|b| (b.0, b.1, b.2, b.3))
    }

    /// Solid ground's radius at direction `a`, looked for near `near` (not
    /// plants, not loose rubble): bounded, so it never walks a whole column.
    fn acc_ground(&self, a: f64, near: f64) -> f64 {
        let (ux, uy) = (a.cos(), a.sin());
        let solid = |r: f64| {
            let c = ((ux * r).floor() as i64, (uy * r).floor() as i64);
            let m = self.world.material(c.0, c.1);
            m != VACUUM && !self.units.is_flora.get(m as usize).copied().unwrap_or(false) && !self.loose_mat.get(m as usize).copied().unwrap_or(false) && !self.loose.contains(&c)
        };
        let mut r = near.floor() + 0.5;
        if solid(r) {
            for _ in 0..200 {
                if !solid(r + 1.0) {
                    return r + 0.5;
                }
                r += 1.0;
            }
            return r;
        }
        for _ in 0..400 {
            if r <= 1.0 {
                break;
            }
            r -= 1.0;
            if solid(r) {
                return r + 0.5;
            }
        }
        r.max(0.0)
    }

    /// The accumulators' work (once a game second).
    pub(crate) fn accumulators_work(&mut self) {
        let spec = self.eco.accumulator.clone();
        if !spec.enabled {
            return;
        }
        let now = self.tick;
        // The first one comes free with the swarm: let go from the mother
        // swarm at landfall, set down a little way from its middle (not where
        // the first flocks dig), landing `land_s` later.
        if !self.acc_dropped {
            self.acc_dropped = true;
            let r0 = self.mother.radius.max(1.0);
            let a = self.mother.centre + spec.start_off_m / r0;
            let g = self.acc_ground(a, self.world.planet.surface_radius(a.cos(), a.sin()));
            // (Feet planted wide, past its hips: a strider's splay, knees high.)
            let foot_a = feet_round(&spec, a, g);
            let foot_r = foot_a.map(|fa| self.acc_ground(fa, g));
            let landed = now + self.ticks(spec.land_s);
            // (It lands with its first fuel, `start_fuel`, as the energy
            // storage ships land charged: brought by the fleet, never credited
            // as delivered, so no mass is spent on it. It carries the swarm
            // until the first deliveries, a couple of minutes in.)
            if self.fuel_bunker.len() != self.stock.kg.len() {
                self.fuel_bunker.resize(self.stock.kg.len(), 0.0);
            }
            for (sym, kg) in &spec.start_fuel {
                if let Some(i) = self.world.planet.mats.elements.index(sym) {
                    self.fuel_bunker[i] += kg;
                }
            }
            self.accumulators.push(Accumulator { id: 0, a, foot_a, foot_r, stride: None, next_leg: 0, goal_a: a, walked: 0.0, pause_until: landed + self.ticks(30.0), dropped: now, landed, hopper_kg: 0.0, hopper_e: 0.0, hopper_el: 0, charge: 0.0, tier: spec.tier, burning: false, next_down: landed, next_up: landed, last: now, trips: Vec::new() });
        }
        for k in 0..self.accumulators.len() {
            let dt = ((now - self.accumulators[k].last) as f64 * self.eco.tick_s).max(0.0);
            self.accumulators[k].last = now;
            if now < self.accumulators[k].landed {
                continue;
            }
            let dev = self.device_at(self.accumulators[k].tier).cloned();
            let (burn_mul, cell_mul) = dev.as_ref().map_or((1.0, 1.0), |d| (d.burn_mul, d.cell_mul));
            let cell_e = spec.cell_e * cell_mul;
            // Couriers arriving: fuel into the hopper, cells into the ships.
            let mut i = 0;
            while i < self.accumulators[k].trips.len() {
                let t = self.accumulators[k].trips[i];
                if t.arrive > now {
                    i += 1;
                    continue;
                }
                self.accumulators[k].trips.swap_remove(i);
                if t.up {
                    self.make_energy(crate::energy::Source::Accumulator, t.e);
                } else {
                    let ac = &mut self.accumulators[k];
                    ac.hopper_kg += t.kg;
                    ac.hopper_e += t.e;
                    ac.hopper_el = t.el;
                }
            }
            // Burning, while its buffer has room: the hopper's mass leaves as
            // exhaust, its energy goes into the buffer.
            let ac = &mut self.accumulators[k];
            let room = (spec.buffer_e - ac.charge).max(0.0);
            let per_kg = if ac.hopper_kg > 1e-9 { ac.hopper_e / ac.hopper_kg } else { 0.0 };
            let kg = (spec.burn_kg_per_s * burn_mul * dt).min(ac.hopper_kg).min(if per_kg > 0.0 { room / per_kg } else { 0.0 });
            ac.burning = kg > 1e-9;
            if ac.burning {
                let e = kg * per_kg;
                ac.hopper_kg -= kg;
                ac.hopper_e = (ac.hopper_e - e).max(0.0);
                ac.charge += e;
                self.acc_exhaust_kg += kg;
            }
            // Couriers leaving: a load of fuel down while the hopper has room,
            // a charged cell up while the ships have room.
            let ac = &self.accumulators[k];
            let ground = ac.foot_r.iter().sum::<f64>() / 4.0;
            let fall = self.ticks(((self.mother.radius - ground).max(10.0)) / spec.courier_mps.max(0.1)).max(1);
            let every = self.ticks(spec.courier_every_s).max(1);
            let tier = ac.tier;
            if now >= ac.next_down {
                let coming: f64 = ac.trips.iter().filter(|t| !t.up).map(|t| t.kg).sum();
                if crate::flag!("DFT_ACCDBG") {
                    let best = self.best_fuel(tier, spec.courier_kg);
                    eprintln!("acc fuel at {:.0} s: hopper {:.0} coming {coming:.0} bunker {:.0} best {:?}", now as f64 * self.eco.tick_s, ac.hopper_kg, self.fuel_bunker.iter().sum::<f64>(), best.map(|b| (self.world.planet.mats.elements.list[b.0].symbol.clone(), b.3.round())));
                }
                if ac.hopper_kg + coming + spec.courier_kg <= spec.hopper_kg {
                    if let Some((el, fuel, oxy, e)) = self.best_fuel(tier, spec.courier_kg) {
                        // (Out of the bunker: paid for in mass when it was set
                        // aside.)
                        let mut got = 0.0;
                        let oi = self.world.planet.mats.elements.index("O");
                        for (i, kg) in [(Some(el), fuel), (oi, oxy)] {
                            if let Some(i) = i {
                                let t = kg.min(self.fuel_bunker[i]);
                                self.fuel_bunker[i] -= t;
                                got += t;
                            }
                        }
                        self.accumulators[k].trips.push(AccTrip { up: false, start: now, arrive: now + fall, kg: got, e: e * got / (fuel + oxy).max(1e-9), el: el as u16 });
                    }
                }
                self.accumulators[k].next_down = now + every;
            }
            if now >= self.accumulators[k].next_up {
                let going: f64 = self.accumulators.iter().flat_map(|a| a.trips.iter()).filter(|t| t.up).map(|t| t.e).sum();
                let ac = &self.accumulators[k];
                if ac.charge >= cell_e && self.energy + going + cell_e <= self.grid.cap {
                    let ac = &mut self.accumulators[k];
                    ac.charge -= cell_e;
                    ac.trips.push(AccTrip { up: true, start: now, arrive: now + fall, kg: 0.0, e: cell_e, el: 0 });
                }
                self.accumulators[k].next_up = now + every;
            }
            self.acc_walk(k, &spec);
        }
        self.energy_ships_work();
    }

    /// Its walk: a stride at a time toward its goal (one foot, the body a
    /// quarter stride), the foot's ground sampled where it lands; grazing at
    /// each goal; a step too steep turns it back.
    fn acc_walk(&mut self, k: usize, spec: &crate::economy::AccumulatorSpec) {
        let now = self.tick;
        if let Some(st) = self.accumulators[k].stride {
            if now < st.end {
                return;
            }
            let ac = &mut self.accumulators[k];
            ac.foot_a[st.leg as usize] = st.to;
            ac.foot_r[st.leg as usize] = st.to_r;
            ac.a = st.body_to;
            ac.walked += (st.body_to - st.body_from).abs() * ac.foot_r.iter().sum::<f64>() / 4.0;
            ac.stride = None;
            // (The ground under its planted feet again: dug away, it settles.)
            for f in 0..4 {
                let (fa, fr) = (self.accumulators[k].foot_a[f], self.accumulators[k].foot_r[f]);
                let g = self.acc_ground(fa, fr);
                self.accumulators[k].foot_r[f] = g;
            }
        }
        let ac = &self.accumulators[k];
        if now < ac.pause_until {
            return;
        }
        let r = (ac.foot_r.iter().sum::<f64>() / 4.0).max(1.0);
        if crate::flag!("DFT_ACCDBG") {
            eprintln!("acc walk at {:.0} s: goal off {:.0} m", now as f64 * self.eco.tick_s, ((ac.goal_a - ac.a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI) * r);
        }
        let d = (ac.goal_a - ac.a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        if (d * r).abs() < spec.step_m * 0.25 {
            // At its goal: graze, then a new goal under the mother swarm.
            let h = crate::noise::hash(ac.id as u64, now as i64, 0, 0xACC0);
            let graze = spec.graze_s[0] + crate::noise::unit(h) * (spec.graze_s[1] - spec.graze_s[0]);
            let span = ((self.mother.half * self.mother.radius - spec.length_m).max(spec.length_m)) / r;
            let step = (crate::noise::unit(h ^ 0x5EED) * 2.0 - 1.0) * spec.roam_m / r;
            let mut g = ac.a + step;
            if ang_dist(g, self.mother.centre) > span {
                g = ac.a - step;
            }
            let pause = self.ticks(graze);
            let ac = &mut self.accumulators[k];
            ac.goal_a = g;
            ac.pause_until = now + pause;
            return;
        }
        let dir = d.signum();
        // Diagonal pairs, leading with the foot at the front of its way
        // (feet rear to front along its length: 0 and 2 the near side, 1 and
        // 3 the far).
        let order = stride_order(dir);
        let leg = order[(ac.next_leg % 4) as usize];
        let step = dir * spec.step_m / r;
        let to = ac.foot_a[leg as usize] + step;
        let to_r = self.acc_ground(to, ac.foot_r[leg as usize]);
        let ac = &self.accumulators[k];
        // (Up no steeper than `slope_deg`; down as far as its legs reach.)
        let rise = to_r - ac.foot_r[leg as usize];
        if crate::flag!("DFT_ACCDBG") {
            eprintln!("acc stride try: leg {leg} foot {:.1} -> {:.1} (rise {rise:.1}), goal off {:.0} m", ac.foot_r[leg as usize], to_r, d * r);
        }
        if rise > spec.step_m * spec.slope_deg.to_radians().tan() || -rise > spec.reach_down_m {
            // Too steep: graze a moment, and turn back.
            let back = ac.a - (ac.goal_a - ac.a);
            let pause = self.ticks(20.0);
            let ac = &mut self.accumulators[k];
            ac.goal_a = back;
            ac.pause_until = now + pause;
            return;
        }
        let body_to = ac.a + step / 4.0;
        let dur = self.ticks(stride_s(spec)).max(1);
        let ac = &mut self.accumulators[k];
        ac.stride = Some(Stride { leg, from: ac.foot_a[leg as usize], to, to_r, body_from: ac.a, body_to, start: now, end: now + dur });
        ac.next_leg = (ac.next_leg + 1) % 4;
    }

    /// The energy storage ships: the reserve's cap is theirs. When the
    /// reserve has no room for another cell, with charge waiting below, for
    /// `build_when_full_s`, the swarm builds another (paid in mass), up to
    /// `max_ships`.
    fn energy_ships_work(&mut self) {
        let es = self.eco.energy.clone();
        let cell = self.eco.accumulator.cell_e * self.device_at(self.accumulators.first().map_or(0, |a| a.tier)).map_or(1.0, |d| d.cell_mul);
        let going: f64 = self.accumulators.iter().flat_map(|a| a.trips.iter()).filter(|t| t.up).map(|t| t.e).sum();
        let full = self.energy + going + cell > self.grid.cap && self.accumulators.iter().any(|a| a.charge >= 0.9 * self.eco.accumulator.buffer_e);
        if !full {
            self.ship_full_since = self.tick;
            return;
        }
        if (self.tick - self.ship_full_since) as f64 * self.eco.tick_s >= es.build_when_full_s && self.energy_ships < es.max_ships && self.mass >= es.ship_mass {
            self.mass -= es.ship_mass;
            self.spent_mass += es.ship_mass;
            self.energy_ships += 1;
            self.grid.cap = self.energy_ships as f64 * es.ship_e;
            self.ship_full_since = self.tick;
            self.ship_built_at.push(self.tick);
        }
    }

    /// The accumulators, for drawing.
    pub fn accumulator_views(&self) -> Vec<AccView> {
        let ts = self.eco.tick_s;
        let spec = &self.eco.accumulator;
        self.accumulators
            .iter()
            .map(|a| AccView {
                id: a.id,
                a: a.a,
                foot_a: a.foot_a,
                foot_r: a.foot_r,
                stride: a.stride.map(|s| (s.leg, s.from, s.to, s.to_r, s.body_from, s.body_to, s.start as f64 * ts, s.end as f64 * ts)),
                walked: a.walked,
                tier: a.tier,
                burning: a.burning,
                hopper: (a.hopper_kg / spec.hopper_kg.max(1.0)).clamp(0.0, 1.0) as f32,
                charge: (a.charge / spec.buffer_e.max(1.0)).clamp(0.0, 1.0) as f32,
                el: a.hopper_el,
                trips: a.trips.iter().map(|t| (t.up, t.start as f64 * ts, t.arrive as f64 * ts, t.el)).collect(),
                mother_r: self.mother.radius,
                dropped: a.dropped as f64 * ts,
                landed: a.landed as f64 * ts,
                facing: match a.stride {
                    Some(st) => if st.to >= st.from { 1.0 } else { -1.0 },
                    None => if (a.goal_a - a.a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI >= 0.0 { 1.0 } else { -1.0 },
                },
            })
            .collect()
    }

    /// The energy storage ships: how many, and when each was built (game s).
    pub fn energy_ship_view(&self) -> (u32, Vec<f64>) {
        (self.energy_ships, self.ship_built_at.iter().map(|&t| t as f64 * self.eco.tick_s).collect())
    }

    /// For saves.
    pub(crate) fn save_accumulators(&self, o: &mut crate::save::W) {
        o.u32(self.energy_ships);
        o.u64(self.ship_full_since);
        o.u8(self.acc_dropped as u8);
        o.f64(self.acc_exhaust_kg);
        o.f64(self.acc_fuel_kg);
        o.u32(self.fuel_bunker.len() as u32);
        for &v in &self.fuel_bunker {
            o.f64(v);
        }
        o.u32(self.ship_built_at.len() as u32);
        for &t in &self.ship_built_at {
            o.u64(t);
        }
        o.u32(self.accumulators.len() as u32);
        for a in &self.accumulators {
            o.u32(a.id);
            for v in [a.a, a.foot_a[0], a.foot_a[1], a.foot_a[2], a.foot_a[3], a.foot_r[0], a.foot_r[1], a.foot_r[2], a.foot_r[3], a.goal_a, a.walked, a.hopper_kg, a.hopper_e, a.charge] {
                o.f64(v);
            }
            for v in [a.pause_until, a.dropped, a.landed, a.next_down, a.next_up, a.last] {
                o.u64(v);
            }
            o.u32(a.hopper_el as u32);
            o.u8(a.tier);
            o.u8(a.next_leg);
            match a.stride {
                Some(s) => {
                    o.u8(1);
                    o.u8(s.leg);
                    for v in [s.from, s.to, s.to_r, s.body_from, s.body_to] {
                        o.f64(v);
                    }
                    o.u64(s.start);
                    o.u64(s.end);
                }
                None => o.u8(0),
            }
            o.u32(a.trips.len() as u32);
            for t in &a.trips {
                o.u8(t.up as u8);
                o.u64(t.start);
                o.u64(t.arrive);
                o.f64(t.kg);
                o.f64(t.e);
                o.u32(t.el as u32);
            }
        }
    }

    pub(crate) fn load_accumulators(&mut self, r: &mut crate::save::R) -> Result<(), String> {
        self.energy_ships = r.u32()?;
        self.ship_full_since = r.u64()?;
        self.acc_dropped = r.u8()? == 1;
        self.acc_exhaust_kg = r.f64()?;
        self.acc_fuel_kg = r.f64()?;
        let n = r.u32()? as usize;
        self.fuel_bunker = (0..n).map(|_| r.f64()).collect::<Result<_, _>>()?;
        let n = r.u32()? as usize;
        self.ship_built_at = (0..n).map(|_| r.u64()).collect::<Result<_, _>>()?;
        let n = r.u32()? as usize;
        self.accumulators.clear();
        for _ in 0..n {
            let id = r.u32()?;
            let v: Vec<f64> = (0..14).map(|_| r.f64()).collect::<Result<_, _>>()?;
            let u: Vec<u64> = (0..6).map(|_| r.u64()).collect::<Result<_, _>>()?;
            let hopper_el = r.u32()? as u16;
            let tier = r.u8()?;
            let next_leg = r.u8()?;
            let stride = if r.u8()? == 1 {
                let leg = r.u8()?;
                let f: Vec<f64> = (0..5).map(|_| r.f64()).collect::<Result<_, _>>()?;
                Some(Stride { leg, from: f[0], to: f[1], to_r: f[2], body_from: f[3], body_to: f[4], start: r.u64()?, end: r.u64()? })
            } else {
                None
            };
            let nt = r.u32()? as usize;
            let mut trips = Vec::with_capacity(nt);
            for _ in 0..nt {
                trips.push(AccTrip { up: r.u8()? == 1, start: r.u64()?, arrive: r.u64()?, kg: r.f64()?, e: r.f64()?, el: r.u32()? as u16 });
            }
            self.accumulators.push(Accumulator { id, a: v[0], foot_a: [v[1], v[2], v[3], v[4]], foot_r: [v[5], v[6], v[7], v[8]], stride, next_leg, goal_a: v[9], walked: v[10], pause_until: u[0], dropped: u[1], landed: u[2], hopper_kg: v[11], hopper_e: v[12], hopper_el, charge: v[13], tier, burning: false, next_down: u[3], next_up: u[4], last: u[5], trips });
        }
        // (The reserve's cap is the ships'; with no accumulator, as it was.)
        if self.eco.accumulator.enabled {
            self.grid.cap = self.energy_ships as f64 * self.eco.energy.ship_e;
        }
        Ok(())
    }

    /// For the state hash.
    pub(crate) fn accumulators_hash(&self, mix: &mut dyn FnMut(u64)) {
        mix(self.energy_ships as u64);
        mix(self.ship_full_since);
        mix(self.fuel_bunker.iter().sum::<f64>().to_bits());
        for a in &self.accumulators {
            for v in [a.a, a.goal_a, a.charge, a.hopper_kg, a.hopper_e, a.foot_r[0], a.foot_r[3]] {
                mix(v.to_bits());
            }
            mix(a.next_down ^ a.next_up.rotate_left(17) ^ a.pause_until.rotate_left(34));
            mix(a.trips.len() as u64 | (a.next_leg as u64) << 32);
            mix(a.stride.map_or(0, |s| s.end));
        }
    }
}
