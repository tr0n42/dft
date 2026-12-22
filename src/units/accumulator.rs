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
    /// Burning now (for drawing), and how hard (the share of its burn rate, 0 to 1).
    pub burning: bool,
    pub burn_frac: f32,
    pub next_down: u64,
    pub next_up: u64,
    /// When it last worked (it works once a game second).
    pub last: u64,
    pub trips: Vec<AccTrip>,
    /// What its device did to the world lately, for drawing (not saved:
    /// the screen's, kept `EVENT_KEEP_S`).
    pub events: Vec<AccEvent>,
    /// When its device last took a cutter (a zap, a swallow; tick).
    pub took_at: u64,
    /// Antimatter: a ground strike coming, where and when (tick; its
    /// warning is the second before).
    pub flare: Option<((f64, f64), u64)>,
    /// Fusion: its star's lash coming, the point it reaches toward and when (tick).
    pub lash: Option<((f64, f64), u64)>,
    /// The mass its device has eaten this run (kg: the black hole's growth; the critics, 18 Dec:
    /// kept by the drawing it depended on the camera).
    pub eaten_kg: f64,
    /// The black hole: what it has pulled in lately (kg, fading over about 6 s): its jets'
    /// strength (Benjamin, 18 Dec: "vary the intensity of the jets as a function of how much
    /// matter was pulled into it recently").
    pub intake: f64,
    /// When its lower jet last knocked ground loose, and last drilled (ticks).
    pub jet_at: (u64, u64),
    /// Its delivery: whether its package has hit, and the crater's floor
    /// under its middle (radius, m; 0 until it is known).
    pub impacted: bool,
    pub pit_r: f64,
}

/// Something an accumulator's device did to the world: where, when (tick),
/// what, and how many (cutters, cells) or how big (kg).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccEvent {
    pub kind: AccEventKind,
    pub at: (f64, f64),
    pub tick: u64,
    pub n: u32,
    pub kg: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccEventKind {
    /// Antimatter: a stray annihilation blasting the ground.
    Flare,
    /// Antimatter: cutters near its heart zapped (`n` of them).
    Zap,
    /// The black hole: cutters pulled in, from round `at`.
    EatCutters,
    /// The black hole: a loose cell of ground pulled in from `at`.
    EatCell,
    /// The black hole: flying rubble pulled in from `at`.
    EatRubble,
    /// Fusion: its star's lash toward `at`, burning `n` cutters in its path.
    Lash,
    /// The black hole: its lower jet knocking the ground under it loose.
    JetLoosen,
    /// The black hole: its lower jet drilling the ground under it.
    JetDrill,
}

/// How long its events are kept for the screen (s).
const EVENT_KEEP_S: f64 = 12.0;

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
    [a - half, a - half / 2.0, a + half / 2.0, a + half]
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

/// The energy store, for drawing (src/cells.rs): each ship (seed, segments,
/// its most, started and last grown in game s), each cell kind's share of
/// the tanks' volume (lightest first), the energy held of each, the cell
/// packed now, the density multiplier, and a segment's combustible E.
#[derive(Clone, Debug, Default)]
pub struct StoreView {
    pub ships: Vec<(u64, u32, u32, f64, f64)>,
    pub layers: [f64; crate::cells::KINDS],
    pub held: [f64; crate::cells::KINDS],
    pub level: u8,
    pub mult: f64,
    pub seg_e: f64,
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
    /// How hard it burns: the share of its device's burn rate burnt this second (0 to 1), so
    /// its fire shows the number (the accuracy critic, 20 Dec).
    pub burn_frac: f32,
    /// Hopper and buffer fill (0 to 1), and the element burning.
    pub hopper: f32,
    pub charge: f32,
    /// What its device has eaten this run (kg).
    pub eaten_kg: f64,
    /// The black hole's jets' strength (0-1): what it pulled in lately.
    pub jet: f32,
    /// The colour of the ground it stands on (its surface colour, 0-255): the fuel and the matter
    /// it eats drawn in the ground's own colours (the director's choices 9 and 13).
    pub ground_rgb: [u8; 3],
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
    /// What its device did to the world lately (game seconds).
    pub events: Vec<(AccEventKind, f64, f64, f64, u32)>,
    /// The body's pull at its surface (m/s²; for what it drips).
    pub g: f64,
    /// Its delivery: the crater's floor under its middle (radius, m; 0 not
    /// yet), how long after hitting it wakes (s), and the body's air's
    /// height (m: its package glows in air).
    pub pit_r: f64,
    pub wake_s: f64,
    pub air_m: f64,
    /// Its package's speed falling (m/s: as it hits).
    pub impact_mps: f64,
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
        if !spec.enabled || !self.burners() || self.exiting() {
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
        // (Only what burns, and oxygen to burn it: anything else sat in the bunker for good.)
        let take: Vec<f64> = got.iter().enumerate().map(|(i, g)| if self.bunker_takes(i) { g * k } else { 0.0 }).collect();
        self.into_bunker(&take);
    }

    /// Whether the bunker takes element `i`: a fuel some landed Accumulator's device burns, or
    /// oxygen.
    fn bunker_takes(&self, i: usize) -> bool {
        let tier = self.accumulators.iter().map(|a| a.tier).max().unwrap_or(self.eco.accumulator.tier);
        Some(i) == self.world.planet.mats.elements.index("O") || self.fuel_yield(i, tier).0 > 0.0
    }

    /// `take` (kg by element) moved from the stockpile into the bunker, as far as the stockpile
    /// has it, paid for in mass.
    fn into_bunker(&mut self, take: &[f64]) {
        let take: Vec<f64> = take.iter().zip(&self.stock.kg).map(|(t, have)| t.min(*have).max(0.0)).collect();
        let moved = self.stock.take_raw_first(&take);
        for (b, t) in self.fuel_bunker.iter_mut().zip(&take) {
            *b += t;
        }
        self.mass -= moved;
        self.spent_mass += moved;
        self.stock_spent += moved;
        self.acc_fuel_kg += moved;
    }

    /// The bunker kept burning from the hold, once a second (Benjamin, 21 Dec: an hour on a
    /// rubble asteroid, 19 Mt in the hold, and every cutter gone). It had been fed only a share
    /// of each delivery: it filled with metals whose oxygen had all burnt, and full, it took no
    /// more deliveries, the oxygen among them; the Accumulator burnt nothing, the swarm built
    /// nothing, and fewer cutters brought fewer deliveries. Now: oxygen for what it holds, from
    /// the stockpile, and when its fuel runs below half, fuel and oxygen from the stockpile as
    /// the stockpile holds them.
    pub(crate) fn feed_bunker(&mut self) {
        let spec = &self.eco.accumulator;
        if !spec.enabled || !self.burners() || self.arrival_holds() || self.exiting() || self.mass <= 0.0 {
            return;
        }
        let n = self.stock.kg.len();
        if self.fuel_bunker.len() != n {
            self.fuel_bunker.resize(n, 0.0);
        }
        let bunker_kg = spec.bunker_kg;
        let Some(oi) = self.world.planet.mats.elements.index("O") else { return };
        let tier = self.accumulators.iter().map(|a| a.tier).max().unwrap_or(spec.tier);
        // Oxygen for everything in it.
        let (mut o_need, mut fuel) = (0.0, 0.0);
        for i in 0..n {
            if i == oi || self.fuel_bunker[i] <= 0.0 {
                continue;
            }
            let (e, o_per) = self.fuel_yield(i, tier);
            if e > 0.0 {
                o_need += self.fuel_bunker[i] * o_per;
                fuel += self.fuel_bunker[i];
            }
        }
        let short = (o_need - self.fuel_bunker[oi]).min(self.mass);
        if short > 1.0 {
            let mut take = vec![0.0; n];
            take[oi] = short;
            self.into_bunker(&take);
        }
        // Fuel, when it runs low: the stockpile's own mix of what burns and oxygen, up to full.
        if fuel < 0.5 * bunker_kg {
            let room = (bunker_kg - self.fuel_bunker.iter().sum::<f64>()).max(0.0).min(self.mass);
            let mix: Vec<f64> = (0..n).map(|i| if self.bunker_takes(i) { self.stock.kg[i].max(0.0) } else { 0.0 }).collect();
            let total: f64 = mix.iter().sum();
            if room > 1.0 && total > 0.0 {
                let take: Vec<f64> = mix.iter().map(|m| m * room / total).collect();
                self.into_bunker(&take);
            }
        }
    }

    /// The best fuel the bunker has for a courier load of `load` kg at
    /// `tier`: energy per kg of the load (fuel and its oxygen) times what
    /// there is to the `abundance_exp`. (element, fuel kg, oxygen kg, E).
    pub(crate) fn best_fuel(&self, tier: u8, load: f64) -> Option<(usize, f64, f64, f64)> {
        let spec = &self.eco.accumulator;
        let o = self.world.planet.mats.elements.index("O");
        let free = |i: usize| -> f64 { self.fuel_bunker.get(i).copied().unwrap_or(0.0) };
        let mut best: Option<(usize, f64, f64, f64, f64)> = None;
        for i in 0..self.fuel_bunker.len() {
            let (e, o_per) = self.fuel_yield(i, tier);
            if e <= 0.0 {
                continue;
            }
            // (What there is, when less than the load: the last few hundred kg of an element
            // were stuck in the bunker; the accuracy critic, 20 Dec.)
            let mut fuel = load / (1.0 + o_per);
            let mut oxy = fuel * o_per;
            let mut part = (free(i) / fuel).min(1.0);
            if oxy > 0.0 {
                part = part.min(o.map_or(0.0, |oi| free(oi) / oxy));
            }
            if part * load < 1e-3 {
                continue;
            }
            fuel *= part;
            oxy *= part;
            let per_load = e / (1.0 + o_per);
            let score = per_load * free(i).max(1.0).powf(spec.abundance_exp);
            if best.is_none_or(|b| score > b.4) {
                best = Some((i, fuel, oxy, e * fuel, score));
            }
        }
        best.map(|b| (b.0, b.1, b.2, b.3))
    }

    /// Solid ground's radius at direction `a`, looked for near `near` (not
    /// plants, not loose rubble): bounded, so it never walks a whole column.
    /// The top of whatever is under direction `a` near radius `near` (rock,
    /// rubble, sand; not air or plants): where something set down on it rests.
    fn acc_top(&self, a: f64, near: f64) -> f64 {
        let (ux, uy) = (a.cos(), a.sin());
        let full = |r: f64| {
            let m = self.world.material((ux * r).floor() as i64, (uy * r).floor() as i64);
            m != VACUUM && !self.units.is_flora.get(m as usize).copied().unwrap_or(false)
        };
        let mut r = near.floor() + 0.5;
        if full(r) {
            for _ in 0..400 {
                if !full(r + 1.0) {
                    return r + 0.5;
                }
                r += 1.0;
            }
            return r;
        }
        for _ in 0..400 {
            r -= 1.0;
            if full(r) {
                return r + 0.5;
            }
        }
        near
    }

    /// Where a foot steps near direction `a` (Benjamin, 20 Dec: "they should sit atop loose rubble
    /// and try not to attach to it if there's a chance of it moving"): of a few places about it
    /// (within `spread` radians), the nearest whose top is rock that can't move (not a loose
    /// material, not a cell in motion); if there is none, `a` itself. The foot stands on top of
    /// whatever is there (`acc_top`), rubble too, never under it.
    fn acc_secure(&self, a: f64, near: f64, spread: f64) -> (f64, f64) {
        let firm = |a: f64| -> Option<f64> {
            let r = self.acc_top(a, near);
            let c = ((a.cos() * (r - 0.5)).floor() as i64, (a.sin() * (r - 0.5)).floor() as i64);
            let m = self.world.material(c.0, c.1);
            let moves = self.loose_mat.get(m as usize).copied().unwrap_or(false) || self.loose.contains(&c);
            (!moves && m != VACUUM).then_some(r)
        };
        for k in [0.0, 0.25, -0.25, 0.5, -0.5, 0.75, -0.75, 1.0, -1.0] {
            let b = a + k * spread;
            if let Some(r) = firm(b) {
                return (b, r);
            }
        }
        (a, self.acc_top(a, near))
    }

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

    /// What its device does to the world round it (once a game second, `dt`
    /// s since the last): antimatter's stray annihilations blasting the
    /// ground and zapping cutters near its heart; the black hole swallowing
    /// cutters near it and the loose ground and flying rubble under it,
    /// their mass turned to charge (Benjamin, 17 Dec; the numbers and their
    /// rarity the art director's).
    fn acc_device_acts(&mut self, k: usize, spec: &crate::economy::AccumulatorSpec, dev: &crate::economy::AccDevice, dt: f64) {
        use crate::noise::{hash, unit};
        let now = self.tick;
        let ts = self.eco.tick_s;
        // (Its events kept for the screen a while.)
        let keep = (EVENT_KEEP_S / ts) as u64;
        self.accumulators[k].events.retain(|e| e.tick + keep >= now);
        // (Nothing until it has woken: its device isn't there to act before (the accuracy critic,
        // 18 Dec).)
        if now < self.accumulators[k].landed + self.ticks(spec.wake_s) {
            return;
        }
        let ac = &self.accumulators[k];
        let id = ac.id as i64;
        let ground = ac.foot_r.iter().sum::<f64>() / 4.0;
        let (ca, sa) = (ac.a.cos(), ac.a.sin());
        let heart = (ca * (ground + spec.heart_up_m), sa * (ground + spec.heart_up_m));
        let under = (ca * ground, sa * ground);
        let walking = ac.stride.is_some();
        let took_at = ac.took_at;
        let u = |salt: u64| unit(hash(now, id, k as i64, salt));
        let mut events: Vec<AccEvent> = Vec::new();
        // ---- Antimatter: the ground strike, a second after its warning ----
        // (Each strike is antimatter let out of its traps: its yield's energy
        // comes out of the charge, a third more for what neutrinos carry off
        // (the accuracy critic, 17 Dec); with too little charge, no strike.)
        let kt = dev.flare_kt.max(1e-3);
        let per_mj = self.eco.accumulator.device.first().map_or(0.25, |d| d.per_mj);
        let cost = kt * 4.184e6 * per_mj * 1.5;
        if let Some((at, t)) = self.accumulators[k].flare {
            if now >= t {
                self.accumulators[k].flare = None;
                if self.accumulators[k].charge >= cost {
                    self.accumulators[k].charge -= cost;
                    self.blast_start(at, kt, 0.0, crate::charge::Charge::Antimatter, &[], 0.0, Some(0.0));
                }
            }
        }
        // (Walking, on a stamp: the strike lands as the foot comes down, the
        // stride's last second its warning: the cinematic critic, 17 Dec,
        // "make the footfall the drum". Standing, any second.)
        let one = self.ticks(1.0).max(1);
        let stamp = self.accumulators[k].stride.map(|s| s.end).filter(|&e| e > now && e <= now + one);
        let (chance, when) = match (walking, stamp) {
            (true, Some(e)) => (if dev.flare_every_s > 0.0 { stride_s(spec) / dev.flare_every_s } else { 0.0 }, e),
            (true, None) => (0.0, now),
            (false, _) => (if dev.flare_idle_s > 0.0 { dt / dev.flare_idle_s } else { 0.0 }, now + self.ticks(1.0).max(1)),
        };
        if dev.flare_kt > 0.0 && self.accumulators[k].flare.is_none() && self.accumulators[k].charge >= cost && u(0xF1A) < chance {
            let off = (u(0xF1B) * 2.0 - 1.0) * dev.flare_m / ground.max(1.0);
            let fa = self.accumulators[k].a + off;
            let gr = self.acc_ground(fa, ground);
            let at = (fa.cos() * gr, fa.sin() * gr);
            let t = when;
            self.accumulators[k].flare = Some((at, t));
            events.push(AccEvent { kind: AccEventKind::Flare, at, tick: t, n: 0, kg: 0.0 });
        }
        // ---- Fusion: the star's lash (Benjamin, 18 Dec: the swarm "didn't take the time to
        // master these exotic technologies but can use them to the detriment of surroundings and
        // cutters around the reactors"; the art director's E12-E13): on a stamp about every
        // `lash_every_s` walking, a flare lashing `lash_m` out from the star toward the ground
        // beside it, burning up to `lash_kill` cutters within `lash_w` of its line. ----
        if let Some((at, t)) = self.accumulators[k].lash {
            if now >= t {
                self.accumulators[k].lash = None;
                let mut burned = 0u32;
                let mut kg = 0.0;
                // (Paid from the charge, as a zap is: none without it (the accuracy critic, 18 Dec).)
                let paid = self.accumulators[k].charge >= dev.lash_e;
                if paid {
                    self.accumulators[k].charge -= dev.lash_e;
                }
                // (Along its whole line, a disc every `lash_w` from the star to the ground: three
                // discs left gaps a cutter lived in.)
                let len = (at.0 - heart.0).hypot(at.1 - heart.1);
                let n = if paid { (len / dev.lash_w.max(1.0)).ceil().max(1.0) as usize } else { 0 };
                for qi in 1..=n {
                    let q = qi as f64 / n as f64;
                    if burned as f64 >= dev.lash_kill {
                        break;
                    }
                    let p = (heart.0 + (at.0 - heart.0) * q, heart.1 + (at.1 - heart.1) * q);
                    let want = (dev.lash_kill as usize).saturating_sub(burned as usize);
                    for (h, i, cp) in self.slots_near(p, dev.lash_w, want) {
                        let (body_kg, load_kg) = self.slot_take(h, i, cp, true);
                        self.acc_zapped_kg += body_kg;
                        kg += body_kg + load_kg;
                        burned += 1;
                    }
                }
                events.push(AccEvent { kind: AccEventKind::Lash, at, tick: now, n: burned, kg });
            }
        }
        if dev.lash_m > 0.0 && self.accumulators[k].lash.is_none() && self.accumulators[k].charge >= dev.lash_e {
            let (chance, when) = match (walking, stamp) {
                (true, Some(e)) => (if dev.lash_every_s > 0.0 { stride_s(spec) / dev.lash_every_s } else { 0.0 }, e),
                (true, None) => (0.0, now),
                (false, _) => (if dev.lash_idle_s > 0.0 { dt / dev.lash_idle_s } else { 0.0 }, now + self.ticks(1.0).max(1)),
            };
            if u(0x1A5) < chance {
                // (Down to the ground, off to one side by up to `lash_m`: it strikes the ground
                // there (the cinematic critic, 18 Dec: aimed in the air it hit nothing).)
                let side = (u(0x1A6) * 2.0 - 1.0) * dev.lash_m;
                let ang = self.accumulators[k].a + side / ground.max(1.0);
                let r = self.acc_ground(ang, ground);
                let at = (ang.cos() * r, ang.sin() * r);
                self.accumulators[k].lash = Some((at, when));
                events.push(AccEvent { kind: AccEventKind::Lash, at, tick: when, n: 0, kg: 0.0 });
            }
        }
        // ---- Fusion's dose (the accuracy critic's challenge, the director's E33): while it burns,
        // cutters near its star wear out faster, by its burn over the square of their distance
        // (seconds of life, added to their flock's pooled wear: they retire sooner at their
        // hauler). Harm that follows the energy actually made. ----
        if dev.dose_s > 0.0 && self.accumulators[k].burning {
            let near = self.slots_near(heart, dev.dose_m, 256);
            for (h, _i, p) in near {
                let r = (p.0 - heart.0).hypot(p.1 - heart.1).max(10.0);
                let wear = dev.dose_s * (10.0 / r).powi(2) * dt;
                if let Some(f) = self.slot_flocks.get_mut(h) {
                    f.wear_s += wear;
                }
            }
        }
        // ---- The black hole's jets (Benjamin, 18 Dec: "let the bay catch the upper jet and be the
        // stream of particles that runs the generators. Then the bottom jet should scorch the
        // ground beneath, sometime dislodging and sometimes drilling holes"): their strength
        // what it pulled in lately; strong, the lower jet now and then knocks the ground under it
        // loose (a small fissure charge's work), and at its strongest drills (a small shaped
        // charge's shaft). ----
        if dev.jet_full_kg > 0.0 {
            self.accumulators[k].intake *= (-dt / 6.0).exp();
            let j = (self.accumulators[k].intake / dev.jet_full_kg).min(1.0);
            let at = (ca * ground, sa * ground);
            let (dis_at, drill_at) = self.accumulators[k].jet_at;
            if j >= 0.75 && now >= drill_at + self.ticks(dev.jet_drill_every_s) && u(0xD811) < dt / 8.0 {
                let off = (u(0xD812) - 0.5) * 6.0 / ground.max(1.0);
                let a2 = self.accumulators[k].a + off;
                let gr = self.acc_ground(a2, ground);
                self.blast_start((a2.cos() * gr, a2.sin() * gr), dev.jet_kt * j, 0.0, crate::charge::Charge::Shaped, &[], 0.0, Some(0.0));
                self.accumulators[k].jet_at.1 = now;
                events.push(AccEvent { kind: AccEventKind::JetDrill, at, tick: now, n: 0, kg: 0.0 });
            } else if j >= 0.35 && now >= dis_at + self.ticks(dev.jet_dislodge_every_s) && u(0xD813) < dt / 6.0 {
                let off = (u(0xD814) - 0.5) * 10.0 / ground.max(1.0);
                let a2 = self.accumulators[k].a + off;
                let gr = self.acc_ground(a2, ground);
                self.blast_start((a2.cos() * gr, a2.sin() * gr), dev.jet_kt * j, 0.0, crate::charge::Charge::Fissure, &[], 0.0, Some(0.0));
                self.accumulators[k].jet_at.0 = now;
                events.push(AccEvent { kind: AccEventKind::JetLoosen, at, tick: now, n: 0, kg: 0.0 });
            }
        }
        // ---- Cutters near its heart: zapped, or swallowed ----
        let (reach, gap, often) = if dev.zap_m > 0.0 { (dev.zap_m, dev.zap_gap_s, dev.zap_every_s) } else { (dev.pull_m, dev.eat_gap_s, 0.0) };
        let zap = dev.zap_m > 0.0;
        let can = if zap { self.accumulators[k].charge >= dev.zap_e } else { self.acc_room(k, spec) > 0.0 };
        if reach > 0.0 && can && now >= took_at + self.ticks(gap) && (often <= 0.0 || u(0x2A9) < dt / often) {
            if let Some(&(h, i, p)) = self.slots_near(heart, reach, 1).first() {
                // (A zap vaporises the cutter, its energy from the charge, and
                // its load falls where it was; a swallowed one goes whole
                // into the hole with its load: the accuracy critic, 17 Dec.)
                let (body_kg, load_kg) = self.slot_take(h, i, p, zap);
                self.accumulators[k].took_at = now;
                if zap {
                    self.accumulators[k].charge -= dev.zap_e;
                    self.acc_zapped_kg += body_kg;
                } else {
                    self.acc_eaten(k, spec, dev, body_kg + load_kg);
                }
                let kind = if zap { AccEventKind::Zap } else { AccEventKind::EatCutters };
                events.push(AccEvent { kind, at: p, tick: now, n: 1, kg: body_kg + load_kg });
            }
        }
        // ---- The black hole: loose ground and rubble under it rise in ----
        if dev.ground_m > 0.0 && dev.eat_cells_s > 0.0 && self.acc_room(k, spec) > 0.0 {
            let r = dev.ground_m;
            // (A whole number of cells a second, the fraction by chance.)
            let want = dev.eat_cells_s * dt;
            let most = want.floor() as usize + (u(0xEA7) < want.fract()) as usize;
            let mut cells: Vec<(f64, (i64, i64))> = Vec::new();
            let (x0, x1) = ((under.0 - r).floor() as i64, (under.0 + r).ceil() as i64);
            let (y0, y1) = ((under.1 - r).floor() as i64, (under.1 + r).ceil() as i64);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let c = (x, y);
                    let d2 = (x as f64 + 0.5 - under.0).powi(2) + (y as f64 + 0.5 - under.1).powi(2);
                    if d2 <= r * r && self.loose.contains(&c) && self.world.material(x, y) != VACUUM {
                        // (Nearest the heart first: the top of the pile.)
                        let dh = (x as f64 + 0.5 - heart.0).powi(2) + (y as f64 + 0.5 - heart.1).powi(2);
                        cells.push((dh, c));
                    }
                }
            }
            cells.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for &(_, c) in cells.iter().take(most) {
                // (Only what its hopper has room for: the hole is fed at the
                // device's own rate, never faster than it burns.)
                let m0 = self.world.material(c.0, c.1);
                if self.acc_room(k, spec) < self.world.planet.mats.get(m0).density {
                    break;
                }
                let Some(m) = self.world.vent_cell(c.0, c.1) else { continue };
                let kg = self.world.planet.mats.get(m).density;
                self.progress.remove(&c);
                self.reserved.remove(&c);
                self.undope(c, true);
                self.open_cell(c);
                self.cell_mined(c);
                self.acc_eaten(k, spec, dev, kg);
                events.push(AccEvent { kind: AccEventKind::EatCell, at: (c.0 as f64 + 0.5, c.1 as f64 + 0.5), tick: now, n: m as u32, kg });
            }
            // Flying rubble near the ground under it or near its heart.
            let adrift = self.bodies.adrift_near(&self.world, &[under, heart], r + 20.0);
            let mut near: Vec<(f64, u64, (f64, f64))> = adrift
                .iter()
                .filter_map(|d| {
                    let dg = (d.at.0 - under.0).hypot(d.at.1 - under.1);
                    let dh = (d.at.0 - heart.0).hypot(d.at.1 - heart.1);
                    (dg <= r || dh <= r).then_some((dh, d.id, d.at))
                })
                .collect();
            near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            for &(_, bid, at) in near.iter().take(dev.eat_rubble_s.max(0.0) as usize) {
                if self.acc_room(k, spec) <= 0.0 {
                    break;
                }
                let kg = self.bodies.swallow(&mut self.world, bid);
                if kg > 0.0 {
                    self.claimed.remove(&bid);
                    self.acc_eaten(k, spec, dev, kg);
                    events.push(AccEvent { kind: AccEventKind::EatRubble, at, tick: now, n: 0, kg });
                }
            }
        }
        let ev = &mut self.accumulators[k].events;
        ev.extend(events);
        // (The newest 96 at most.)
        if ev.len() > 96 {
            let drop = ev.len() - 96;
            ev.drain(..drop);
        }
    }

    /// Mass eaten by accumulator k's device (kg): its energy into the
    /// buffer, as far as the buffer has room (the rest lost as heat).
    fn acc_eaten(&mut self, k: usize, spec: &crate::economy::AccumulatorSpec, dev: &crate::economy::AccDevice, kg: f64) {
        // (Straight into its buffer at `eat_e_per_kg`, a small yield: the
        // fields drag it in and most of it falls in cold. Fed through its
        // hopper at the device's yield, it ate a cell every 100 s or so,
        // never to be seen: the accuracy critic's one-rate story is left to
        // Benjamin, 17 Dec.)
        self.acc_eaten_kg += kg;
        // (Onto the grid at once, as far as the reserve has room (the power economy, Benjamin,
        // 20 Dec); its buffer below only shows it.)
        let e = (kg * dev.eat_e_per_kg).min((self.grid.cap - self.energy).max(0.0));
        if e > 0.0 {
            self.make_energy(crate::energy::Source::Accumulator, e);
        }
        let ac = &mut self.accumulators[k];
        ac.eaten_kg += kg;
        ac.intake += kg;
        ac.charge = (ac.charge + kg * dev.eat_e_per_kg).min((spec.buffer_e * dev.cell_mul).max(ac.charge));
    }

    /// Room for what the device takes in (kg): always, for now (see
    /// `acc_eaten`).
    fn acc_room(&self, _k: usize, _spec: &crate::economy::AccumulatorSpec) -> f64 {
        f64::INFINITY
    }

    /// One Accumulator let go from the mother swarm now over angle `a`,
    /// landing `land_s` later.
    fn acc_let_go(&mut self, spec: &crate::economy::AccumulatorSpec, id: u32, a: f64, tier: u8) {
        let now = self.tick;
        let g = self.acc_ground(a, self.world.planet.surface_radius(a.cos(), a.sin()));
        // (Feet planted wide, past its hips: a strider's splay, knees high.)
        let foot_a = feet_round(spec, a, g);
        let foot_r = foot_a.map(|fa| self.acc_ground(fa, g));
        let landed = now + self.ticks(spec.land_s);
        self.accumulators.push(Accumulator { id, a, foot_a, foot_r, stride: None, next_leg: 0, goal_a: a, walked: 0.0, pause_until: landed + self.ticks(spec.wake_s), dropped: now, landed, hopper_kg: if self.arrival.active { spec.hopper_kg } else { 0.0 }, hopper_e: 0.0, hopper_el: 0, charge: 0.0, tier, burning: false, burn_frac: 0.0, next_down: landed + self.ticks(spec.wake_s), next_up: landed + self.ticks(spec.wake_s), last: now, trips: Vec::new(), events: Vec::new(), took_at: 0, flare: None, lash: None, eaten_kg: 0.0, intake: 0.0, jet_at: (0, 0), impacted: false, pit_r: 0.0 });
    }

    /// An Accumulator dropped over a point with the device asked for (0 the
    /// furnace .. 4 the black hole): the Watch panel's testbed. Its id, or
    /// why none.
    pub(crate) fn drop_accumulator(&mut self, over: (f64, f64), tier: u8) -> Result<u32, String> {
        let spec = self.eco.accumulator.clone();
        if !spec.enabled {
            return Err("the Accumulator is switched off in economy.toml".into());
        }
        if !self.acc_dropped {
            return Err("the swarm hasn't let go of its own Accumulator yet: try again in a moment".into());
        }
        if self.accumulators.len() >= 16 {
            return Err("there are 16 Accumulators already".into());
        }
        let tier = tier.min(spec.device.len().saturating_sub(1) as u8);
        let id = self.accumulators.iter().map(|a| a.id + 1).max().unwrap_or(0);
        self.acc_let_go(&spec, id, over.1.atan2(over.0), tier);
        Ok(id)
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
            // (None on a body too small for one: its furnace ship powers it, units/furnace.rs.)
            for h_i in 0..if spec.drop { spec.herd.max(1) } else { 0 } {
                // (A herd for the performance bench: side by side 260 m apart, alternately either side
                // of the first, their devices in turn.)
                let k_h = h_i as f64;
                let side = if h_i % 2 == 1 { -1.0 } else { 1.0 };
                let a = self.mother.centre + (spec.start_off_m + side * ((k_h + 1.0) / 2.0).floor() * 260.0) / r0;
                let tier = if spec.herd > 1 { ((spec.tier as u32 + h_i) % spec.device.len().max(1) as u32) as u8 } else { spec.tier };
                self.acc_let_go(&spec, h_i, a, tier);
            }
        }
        if now % self.ticks(1.0) == 0 {
            self.feed_bunker();
        }
        for k in 0..self.accumulators.len() {
            let dt = ((now - self.accumulators[k].last) as f64 * self.eco.tick_s).max(0.0);
            self.accumulators[k].last = now;
            if now < self.accumulators[k].landed {
                continue;
            }
            // Its package hits: a kinetic strike where it comes down (the
            // crater it sits in); two seconds on, the crater's floor under it.
            if !self.accumulators[k].impacted {
                self.accumulators[k].impacted = true;
                let ac = &self.accumulators[k];
                let g = ac.foot_r.iter().sum::<f64>() / 4.0;
                let over = (ac.a.cos() * (g + 50.0), ac.a.sin() * (g + 50.0));
                let heading = if (ac.goal_a - ac.a) >= 0.0 { 1.0 } else { -1.0 };
                // (None with no package mass: `Economy::load_flown`'s older
                // tests.)
                if spec.pod_kg > 0.0 {
                    // (Its mass chosen for the crater it should dig, `crater_m`
                    // across, on whatever ground it hits, at most `pod_kg`:
                    // the impact model moves ground cell by cell, ejecta in a
                    // sheet at 45 degrees, only for craters under about 290 m;
                    // bigger, it fell back to a buried blast that threw slabs
                    // straight up. Benjamin, 17 Dec: "shouldn't the crater be
                    // much bigger and material being ejected primarily side to
                    // side but also up and out?")
                    let mk = |m: f64| crate::swarm::Impactor { mass_kg: m, speed_mps: spec.impact_mps, aspect: spec.impact_aspect, density: spec.impact_density, angle_deg: 90.0, heading };
                    // (Where the strike itself goes in: its own ground.)
                    let entry = self.kinetic_point(over, &mk(spec.pod_kg)).2;
                    let (mut lo, mut hi) = (1.0e3f64, spec.pod_kg);
                    if self.transient(&mk(hi), entry).dt > spec.crater_m || self.transient(&mk(hi), entry).too_big() {
                        for _ in 0..40 {
                            let mid = (lo * hi).sqrt();
                            let tr = self.transient(&mk(mid), entry);
                            if tr.dt > spec.crater_m || tr.too_big() { hi = mid } else { lo = mid }
                        }
                        hi = lo;
                    }
                    self.kinetic_strike(over, mk(hi));
                }
            }
            if self.accumulators[k].pit_r == 0.0 && now >= self.accumulators[k].landed + self.ticks(2.0) {
                let ac = &self.accumulators[k];
                let g = ac.foot_r.iter().sum::<f64>() / 4.0;
                // (The top of whatever is there, rubble too: under the crater's
                // loose fill was the bedrock, and it was drawn sunk 100 m in
                // the ground; the accuracy critic, 17 Dec.)
                let pit = self.acc_top(ac.a, g);
                self.accumulators[k].pit_r = pit.max(1.0);
                // (Its feet on the crater's ground, wherever it now is.)
                for f in 0..4 {
                    let (fa, fr) = (self.accumulators[k].foot_a[f], self.accumulators[k].foot_r[f]);
                    let gr = self.acc_top(fa, fr);
                    self.accumulators[k].foot_r[f] = gr;
                }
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
                // (Couriers are its picture only: the energy was booked as it burnt, below.)
                if !t.up {
                    let ac = &mut self.accumulators[k];
                    ac.hopper_kg += t.kg;
                    ac.hopper_el = t.el;
                }
            }
            // The power economy (Benjamin, 20 Dec: "the accumulator is just a visual representation
            // of what's happening in the overall power economy. numbers shouldn't rely on whether a
            // specific reactor is considered running or not"): each landed Accumulator adds its
            // device's burn rate; that much fuel leaves the bunker for the best fuel its device
            // takes, and its energy goes onto the grid at once, as far as the reserve has room (so
            // fuel isn't burnt into a full reserve). Its hopper, buffer and couriers only show it.
            let reserve_room = (self.grid.cap - self.energy).max(0.0);
            let want_kg = spec.burn_kg_per_s * burn_mul * dt;
            let mut burnt = (0.0, 0.0);
            // (Not before it wakes: it booked a ship's worth while drawn folded and dark in its
            // crater; the accuracy critic, 20 Dec.)
            let awake = now >= self.accumulators[k].landed + self.ticks(spec.wake_s);
            if awake && want_kg > 0.0 && reserve_room > 0.0 {
                if let Some((el, fuel, oxy, e)) = self.best_fuel(self.accumulators[k].tier, want_kg) {
                    let per_kg = e / (fuel + oxy).max(1e-9);
                    let share = if per_kg > 0.0 { (reserve_room / (per_kg * (fuel + oxy))).min(1.0) } else { 0.0 };
                    let oi = self.world.planet.mats.elements.index("O");
                    let mut got = 0.0;
                    for (i, kg) in [(Some(el), fuel * share), (oi, oxy * share)] {
                        if let Some(i) = i {
                            let t = kg.min(self.fuel_bunker[i]);
                            self.fuel_bunker[i] -= t;
                            got += t;
                        }
                    }
                    if got > 0.0 {
                        self.make_energy(crate::energy::Source::Accumulator, got * per_kg);
                        self.acc_exhaust_kg += got;
                        burnt = (got, got * per_kg);
                    }
                }
            }
            // (Its picture: burning while the economy burns its share; the hopper drawn down by
            // it, its buffer filled by it for its cells to carry up.)
            let ac = &mut self.accumulators[k];
            // (Its buffer holds as many cells as the furnace's does: a device whose cells are 20
            // times bigger never filled one in a buffer of the furnace's size, so it never sent
            // one up (the accuracy critic, 18 Dec).)
            ac.burning = burnt.0 > 1e-9;
            ac.burn_frac = if want_kg > 0.0 { (burnt.0 / want_kg).clamp(0.0, 1.0) as f32 } else { 0.0 };
            ac.hopper_kg = (ac.hopper_kg - burnt.0).max(0.0);
            ac.charge = (ac.charge + burnt.1).min(spec.buffer_e * cell_mul);
            // Couriers leaving: a load of fuel down while the hopper has room,
            // a charged cell up while the ships have room.
            let ac = &self.accumulators[k];
            let ground = ac.foot_r.iter().sum::<f64>() / 4.0;
            let fall = self.ticks(((self.mother.radius - ground).max(10.0)) / spec.courier_mps.max(0.1)).max(1);
            let every = self.ticks(spec.courier_every_s).max(1);
            let tier = ac.tier;
            // (No fuel down till the arrival's cargo ship is loaded: it lands with a full hopper.)
            if now >= ac.next_down && !self.arrival_holds() {
                let coming: f64 = ac.trips.iter().filter(|t| !t.up).map(|t| t.kg).sum();
                if crate::flag!("DFT_ACCDBG") {
                    let best = self.best_fuel(tier, spec.courier_kg);
                    eprintln!("acc fuel at {:.0} s: hopper {:.0} coming {coming:.0} bunker {:.0} best {:?}", now as f64 * self.eco.tick_s, ac.hopper_kg, self.fuel_bunker.iter().sum::<f64>(), best.map(|b| (self.world.planet.mats.elements.list[b.0].symbol.clone(), b.3.round())));
                }
                if ac.hopper_kg + coming + spec.courier_kg <= spec.hopper_kg {
                    // (A load of the fuel it would take, flown down for the picture: the bunker
                    // pays only as the economy burns, above.)
                    if let Some((el, fuel, oxy, _)) = self.best_fuel(tier, spec.courier_kg) {
                        self.accumulators[k].trips.push(AccTrip { up: false, start: now, arrive: now + fall, kg: fuel + oxy, e: 0.0, el: el as u16 });
                    }
                }
                self.accumulators[k].next_down = now + every;
            }
            if now >= self.accumulators[k].next_up {
                if self.accumulators[k].charge >= cell_e {
                    let ac = &mut self.accumulators[k];
                    ac.charge -= cell_e;
                    ac.trips.push(AccTrip { up: true, start: now, arrive: now + fall, kg: 0.0, e: cell_e, el: 0 });
                }
                self.accumulators[k].next_up = now + every;
            }
            if let Some(dev) = &dev {
                self.acc_device_acts(k, &spec, dev, dt);
            }
            self.acc_walk(k, &spec);
        }
        self.energy_ships_work();
    }

    /// Its walk: a stride at a time toward its goal (one foot, the body a
    /// quarter stride), the foot's ground sampled where it lands; grazing at
    /// each goal; a step too steep turns it back.
    /// A foot's stamp: up to `stomp_cells` exposed cells within `stomp_r_m` of where it landed
    /// lifted out and thrown up and away from the foot at about `stomp_mps`, as rubble. No blast.
    fn acc_stomp(&mut self, k: usize, leg: usize, a: f64, r: f64, spec: &crate::economy::AccumulatorSpec) {
        let open = |w: &crate::world::World, m: MatId| m == VACUUM || w.planet.mats.get(m).state == crate::materials::State::Gas || self.units.is_flora.get(m as usize).copied().unwrap_or(false);
        let (up, side) = ((a.cos(), a.sin()), (-a.sin(), a.cos()));
        // (From the top of whatever lies there, loose rubble too: the ground the foot stands on
        // is under it.)
        let mut g = self.acc_ground(a, r);
        for _ in 0..60 {
            let c = ((up.0 * (g + 0.5)).floor() as i64, (up.1 * (g + 0.5)).floor() as i64);
            if open(&self.world, self.world.material(c.0, c.1)) {
                break;
            }
            g += 1.0;
        }
        let at = (up.0 * g, up.1 * g);
        let rr = spec.stomp_r_m.max(1.0);
        let n = rr.ceil() as i64;
        let (cx, cy) = (at.0.floor() as i64, at.1.floor() as i64);
        let mut cells: Vec<(i64, i64)> = Vec::new();
        for dy in -n..=n {
            for dx in -n..=n {
                let (x, y) = (cx + dx, cy + dy);
                let (px, py) = (x as f64 + 0.5 - at.0, y as f64 + 0.5 - at.1);
                if px.hypot(py) > rr {
                    continue;
                }
                let m = self.world.material(x, y);
                if open(&self.world, m) || self.world.planet.mats.get(m).state == crate::materials::State::Liquid {
                    continue;
                }
                // (Exposed: open to the sky (or the air) on some side.)
                if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| open(&self.world, self.world.material(x + d.0, y + d.1))) {
                    cells.push((x, y));
                }
            }
        }
        let (now, id) = (self.tick, self.accumulators[k].id as i64);
        let u = |i: u64, salt: u64| crate::noise::unit(crate::noise::hash(now, id, leg as i64 * 1000 + i as i64, salt));
        // (The ones nearest the foot first.)
        cells.sort_by(|p, q| {
            let d = |c: &(i64, i64)| (c.0 as f64 + 0.5 - at.0).hypot(c.1 as f64 + 0.5 - at.1);
            d(p).partial_cmp(&d(q)).unwrap_or(std::cmp::Ordering::Equal).then(p.cmp(q))
        });
        if std::env::var_os("DFT_STOMP_LOG").is_some() {
            eprintln!("stomp: {:.2} s leg {} at ({:.0}, {:.0}): {} exposed cells, throwing {}", self.time(), leg, at.0, at.1, cells.len(), cells.len().min(spec.stomp_cells as usize));
        }
        for (i, &(x, y)) in cells.iter().take(spec.stomp_cells as usize).enumerate() {
            let Some(m) = self.world.lift_cell(x, y) else { continue };
            let from = (x as f64 + 0.5, y as f64 + 0.5);
            // (Out from the foot to its side, and up: a splash, the nearer ones the higher.)
            let off = (from.0 - at.0) * side.0 + (from.1 - at.1) * side.1;
            let way = if off.abs() < 0.3 { if u(i as u64, 1) < 0.5 { -1.0 } else { 1.0 } } else { off.signum() };
            let v = spec.stomp_mps * (0.6 + 0.8 * u(i as u64, 2));
            let tilt = 0.35 + 0.5 * u(i as u64, 3);
            let vel = (up.0 * v * (1.0 - tilt * 0.5) + side.0 * way * v * tilt, up.1 * v * (1.0 - tilt * 0.5) + side.1 * way * v * tilt);
            if let Some(t) = self.bodies.throw(&mut self.world, from, m, vel) {
                self.loose.insert(t);
                self.world.set_look(t.0, t.1, crate::world::Look::RUBBLE);
                self.settling.insert(t);
                self.scrap_landed(t);
            }
        }
    }

    fn acc_walk(&mut self, k: usize, spec: &crate::economy::AccumulatorSpec) {
        let now = self.tick;
        // (Its planted feet on top of whatever is under them now, every second, mid-stride too:
        // rubble thrown or slid over a foot lifts it, ground dug away from under it lets it
        // settle. Set only when a stride ended, rubble a stamp threw over the other feet buried
        // them until their next step (Benjamin, 20 Dec: "the feet of the accumulator are still
        // sinking into loose rubble").)
        let swinging = self.accumulators[k].stride.filter(|s| now < s.end).map(|s| s.leg as usize);
        for f in 0..4 {
            if Some(f) == swinging {
                continue;
            }
            let (fa, fr) = (self.accumulators[k].foot_a[f], self.accumulators[k].foot_r[f]);
            let g = self.acc_top(fa, fr);
            if std::env::var_os("DFT_FOOT_LOG").is_some() && (g - fr).abs() > 1.5 {
                eprintln!("foot: {:.0} s foot {f}: {:+.1} m to the top of what is under it", self.time(), g - fr);
            }
            self.accumulators[k].foot_r[f] = g;
        }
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
            // (The foot stamps down hard enough to throw the ground aside: the exposed ground under
            // it thrown up and out as rubble (Benjamin, 18 Dec: "stomp down onto the ground,
            // blasting material away and showing the weight of the bot"; "we don't need shock
            // fronts per footfall. just ejected material").)
            if spec.stomp_cells > 0 {
                self.acc_stomp(k, st.leg as usize, st.to, st.to_r, spec);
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
            // At its goal: a moment's pause, then wandering on (Benjamin, 17
            // Dec: "always be roaming the planet, pacing back and forth
            // underneath the mother swarm and maybe just outside of it. it
            // needs to be wadnering, not walking with purpose, almost like
            // it's grazing"): a short way either way, back toward the
            // middle once it is past the mother swarm's edge and `roam_out_m`.
            let h = crate::noise::hash(ac.id as u64, now as i64, 0, 0xACC0);
            let graze = spec.graze_s[0] + crate::noise::unit(h) * (spec.graze_s[1] - spec.graze_s[0]);
            let span = (self.mother.half * self.mother.radius + spec.roam_out_m) / r;
            let len = (0.3 + 0.7 * crate::noise::unit(h ^ 0x5EEE)) * spec.roam_m / r;
            let sign = if crate::noise::unit(h ^ 0x5EED) < 0.5 { -1.0 } else { 1.0 };
            let mut g = ac.a + sign * len;
            if ang_dist(g, self.mother.centre) > span {
                g = ac.a - sign * len;
            }
            if ang_dist(g, self.mother.centre) > span {
                // (Strayed past it: back toward the middle.)
                let back = (self.mother.centre - ac.a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
                g = ac.a + back.signum() * len;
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
        // (Firm rock within a fifth of a stride of where it would step, if there is any; on top of
        // the rubble if not.)
        let (to, to_r) = self.acc_secure(ac.foot_a[leg as usize] + step, ac.foot_r[leg as usize], (step * 0.2).abs());
        let ac = &self.accumulators[k];
        // (Up no steeper than `slope_deg`; down as far as its legs reach.)
        let rise = to_r - ac.foot_r[leg as usize];
        if crate::flag!("DFT_ACCDBG") {
            eprintln!("acc stride try: leg {leg} foot {:.1} -> {:.1} (rise {rise:.1}), goal off {:.0} m", ac.foot_r[leg as usize], to_r, d * r);
        }
        // (Crawling out of its crater, for a while after it wakes: steeper.)
        let slope = if now < ac.landed + self.ticks(spec.wake_s + spec.climb_s) { spec.climb_deg.max(spec.slope_deg) } else { spec.slope_deg };
        if rise > spec.step_m * slope.to_radians().tan() || -rise > spec.reach_down_m {
            // Too steep: graze a moment, and turn back.
            let back = ac.a - (ac.goal_a - ac.a);
            let pause = self.ticks(spec.graze_s[1].max(1.0));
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

    /// The energy storage ships (src/cells.rs): the reserve's cap is their
    /// tanks'. When the reserve has had no room for an Accumulator's next
    /// second of burning, with fuel waiting, for `build_when_full_s`, the
    /// newest ship that can grows a tank segment (paid in mass); when every
    /// one is at its most, a new ship is started, up to `max_ships`.
    fn energy_ships_work(&mut self) {
        // (The arrival builds the first itself: units/arrival.rs; none once the swarm is leaving.)
        if self.arrival_building() || self.exiting() {
            return;
        }
        let es = self.eco.energy.clone();
        // (Full: an awake Accumulator's burning is held back for want of room in the reserve
        // (one second of its burn would overflow it) with fuel there to burn. Not the size of a
        // cell: cells are only its picture now, and an antimatter or black-hole cell (100,000 E)
        // was bigger than the starting reserve, so ships were built at an empty one; the
        // accuracy critic, 20 Dec.)
        let spec = &self.eco.accumulator;
        let room = (self.grid.cap - self.energy).max(0.0);
        let full = self.accumulators.iter().any(|a| {
            self.tick >= a.landed + self.ticks(spec.wake_s)
                && self.best_fuel(a.tier, spec.burn_kg_per_s * self.device_at(a.tier).map_or(1.0, |d| d.burn_mul)).is_some_and(|(_, _, _, e)| e > room)
        }) || self.furnace_full();
        if !full {
            self.store.full_since = self.tick;
            return;
        }
        if ((self.tick - self.store.full_since) as f64 * self.eco.tick_s) < es.build_when_full_s * self.rmult("energy.build") {
            return;
        }
        let growing = self.store.ships.iter().rposition(|s| s.segs < s.max_segs);
        let cost = match growing {
            Some(_) => es.seg_mass,
            None if (self.store.ships.len() as u32) < es.max_ships => es.seg_mass * es.new_segs as f64,
            None => return,
        };
        if self.mass < cost {
            return;
        }
        self.mass -= cost;
        self.spent_mass += cost;
        match growing {
            Some(i) => {
                self.store.ships[i].segs += 1;
                self.store.ships[i].grown = self.tick;
            }
            None => self.store.start_ship(es.new_segs, es.segs, self.tick),
        }
        self.store.full_since = self.tick;
        self.grid.cap = self.swarm_cache() + self.store.cap(self.seg_e(), self.cell_mult(), self.cell_level());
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
                burn_frac: a.burn_frac,
                hopper: (a.hopper_kg / spec.hopper_kg.max(1.0)).clamp(0.0, 1.0) as f32,
                charge: (a.charge / (spec.buffer_e * self.device_at(a.tier).map_or(1.0, |d| d.cell_mul)).max(1.0)).clamp(0.0, 1.0) as f32,
                eaten_kg: a.eaten_kg,
                jet: self.device_at(a.tier).filter(|d| d.jet_full_kg > 0.0).map_or(0.0, |d| (a.intake / d.jet_full_kg).min(1.0)) as f32,
                ground_rgb: {
                    let g = a.foot_r.iter().sum::<f64>() / 4.0 - 1.0;
                    let m = self.world.material((a.a.cos() * g).floor() as i64, (a.a.sin() * g).floor() as i64);
                    if m == VACUUM { [128, 100, 70] } else { self.world.planet.mats.get(m).colour }
                },
                el: a.hopper_el,
                trips: a.trips.iter().map(|t| (t.up, t.start as f64 * ts, t.arrive as f64 * ts, t.el)).collect(),
                mother_r: self.mother.radius,
                dropped: a.dropped as f64 * ts,
                landed: a.landed as f64 * ts,
                facing: match a.stride {
                    Some(st) => if st.to >= st.from { 1.0 } else { -1.0 },
                    None => if (a.goal_a - a.a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI >= 0.0 { 1.0 } else { -1.0 },
                },
                events: a.events.iter().map(|e| (e.kind, e.at.0, e.at.1, e.tick as f64 * ts, e.n)).collect(),
                g: self.world.planet.real_surface_gravity(),
                pit_r: a.pit_r,
                impact_mps: spec.impact_mps,
                wake_s: spec.wake_s,
                air_m: self.world.planet.spec.atmosphere_m,
            })
            .collect()
    }

    /// The energy store, for drawing: its ships (with when each was started
    /// and last grew, game s), each cell kind's share of the tanks (lightest
    /// first), and the cell the swarm packs now.
    pub fn store_view(&self) -> StoreView {
        let ts = self.eco.tick_s;
        StoreView {
            ships: self.store.ships.iter().map(|s| (s.seed, s.segs, s.max_segs, s.built as f64 * ts, s.grown as f64 * ts)).collect(),
            layers: self.store.layers(self.seg_e(), self.cell_mult()),
            held: self.store.held,
            level: self.cell_level() as u8,
            mult: self.cell_mult(),
            seg_e: self.seg_e(),
        }
    }

    /// For saves.
    pub(crate) fn save_accumulators(&self, o: &mut crate::save::W, version: u32) {
        if version >= 26 {
            o.f64(self.acc_eaten_kg);
            o.f64(self.acc_zapped_kg);
        }
        if version >= 31 {
            self.store.save(o);
        } else {
            o.u32(self.store.ships.len() as u32);
            o.u64(self.store.full_since);
        }
        o.u8(self.acc_dropped as u8);
        o.f64(self.acc_exhaust_kg);
        o.f64(self.acc_fuel_kg);
        o.u32(self.fuel_bunker.len() as u32);
        for &v in &self.fuel_bunker {
            o.f64(v);
        }
        if version < 31 {
            o.u32(self.store.ships.len() as u32);
            for s in &self.store.ships {
                o.u64(s.built);
            }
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
            if version >= 27 {
                o.u8(a.impacted as u8);
                o.f64(a.pit_r);
            }
            if version >= 26 {
                o.u64(a.took_at);
                match a.flare {
                    Some((at, t)) => {
                        o.u8(1);
                        o.f64(at.0);
                        o.f64(at.1);
                        o.u64(t);
                    }
                    None => o.u8(0),
                }
            }
            if version >= 28 {
                match a.lash {
                    Some((at, t)) => {
                        o.u8(1);
                        o.f64(at.0);
                        o.f64(at.1);
                        o.u64(t);
                    }
                    None => o.u8(0),
                }
            }
            if version >= 29 {
                o.f64(a.eaten_kg);
            }
            if version >= 30 {
                o.f64(a.intake);
                o.u64(a.jet_at.0);
                o.u64(a.jet_at.1);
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

    pub(crate) fn load_accumulators(&mut self, r: &mut crate::save::R, version: u32) -> Result<(), String> {
        if version >= 26 {
            self.acc_eaten_kg = r.f64()?;
            self.acc_zapped_kg = r.f64()?;
        }
        // (Before version 31 the ships were a count, each 25,000 E: five segments.)
        let old_ships = if version >= 31 {
            self.store = crate::cells::Store::load(r)?;
            None
        } else {
            let n = r.u32()?;
            let since = r.u64()?;
            Some((n, since))
        };
        self.acc_dropped = r.u8()? == 1;
        self.acc_exhaust_kg = r.f64()?;
        self.acc_fuel_kg = r.f64()?;
        let n = r.u32()? as usize;
        self.fuel_bunker = (0..n).map(|_| r.f64()).collect::<Result<_, _>>()?;
        if let Some((n, since)) = old_ships {
            let k = r.u32()? as usize;
            let built: Vec<u64> = (0..k).map(|_| r.u64()).collect::<Result<_, _>>()?;
            let mut st = crate::cells::Store::default();
            for i in 0..n as usize {
                st.start_ship(5, self.eco.energy.segs, built.get(i).copied().unwrap_or(0));
            }
            st.full_since = since;
            self.store = st;
        }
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
            let (impacted, pit_r) = if version >= 27 { (r.u8()? == 1, r.f64()?) } else { (true, 0.0) };
            let took_at = if version >= 26 { r.u64()? } else { 0 };
            let flare = if version >= 26 && r.u8()? == 1 { Some(((r.f64()?, r.f64()?), r.u64()?)) } else { None };
            let lash = if version >= 28 && r.u8()? == 1 { Some(((r.f64()?, r.f64()?), r.u64()?)) } else { None };
            let eaten_kg = if version >= 29 { r.f64()? } else { 0.0 };
            let (intake, jet_at) = if version >= 30 { (r.f64()?, (r.u64()?, r.u64()?)) } else { (0.0, (0, 0)) };
            let nt = r.u32()? as usize;
            let mut trips = Vec::with_capacity(nt);
            for _ in 0..nt {
                trips.push(AccTrip { up: r.u8()? == 1, start: r.u64()?, arrive: r.u64()?, kg: r.f64()?, e: r.f64()?, el: r.u32()? as u16 });
            }
            self.accumulators.push(Accumulator { id, a: v[0], foot_a: [v[1], v[2], v[3], v[4]], foot_r: [v[5], v[6], v[7], v[8]], stride, next_leg, goal_a: v[9], walked: v[10], pause_until: u[0], dropped: u[1], landed: u[2], hopper_kg: v[11], hopper_e: v[12], hopper_el, charge: v[13], tier, burning: false, burn_frac: 0.0, next_down: u[3], next_up: u[4], last: u[5], trips, events: Vec::new(), took_at, flare, lash, eaten_kg, intake, jet_at, impacted, pit_r });
        }
        // (The reserve's cap is the ships': set once the upgrades' levels are read.)
        Ok(())
    }

    /// For the state hash.
    pub(crate) fn accumulators_hash(&self, mix: &mut dyn FnMut(u64)) {
        self.store.hash(mix);
        mix(self.fuel_bunker.iter().sum::<f64>().to_bits());
        mix(self.acc_eaten_kg.to_bits());
        for a in &self.accumulators {
            for v in [a.a, a.goal_a, a.charge, a.hopper_kg, a.hopper_e, a.foot_r[0], a.foot_r[3]] {
                mix(v.to_bits());
            }
            mix(a.next_down ^ a.next_up.rotate_left(17) ^ a.pause_until.rotate_left(34));
            mix(a.trips.len() as u64 | (a.next_leg as u64) << 32);
            mix(a.stride.map_or(0, |s| s.end) ^ a.took_at.rotate_left(29));
            if let Some((at, t)) = a.flare {
                mix(at.0.to_bits() ^ at.1.to_bits().rotate_left(13) ^ t.rotate_left(41));
            }
            if let Some((at, t)) = a.lash {
                mix(at.0.to_bits().rotate_left(7) ^ at.1.to_bits().rotate_left(23) ^ t.rotate_left(47));
            }
            mix(a.eaten_kg.to_bits().rotate_left(11));
            mix(a.intake.to_bits().rotate_left(29) ^ a.jet_at.0.rotate_left(3) ^ a.jet_at.1.rotate_left(37));
            mix(a.pit_r.to_bits() ^ a.impacted as u64);
        }
    }
}
