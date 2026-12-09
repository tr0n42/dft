//! The ion cannon (docs/destructive-toybox.md, "Ion cannon"; Benjamin, 9 Dec:
//! "something that strikes the earth, burrows into it, and melts the
//! sidewalls while also vaporizing a lot of material... turning into glass,
//! obsidian... at different angles"). Designed with the three critics:
//! docs/critiques/2026-12-09-ion-design/.
//!
//! A charged-particle beam from orbit, called in on a point at an angle. Of
//! its power a share reaches the ground (the rest heats the air it crosses).
//! Each tick its energy runs down its axis, free through the shaft it has
//! bored, and is spent on the rock at the shaft's face: each cell costs what
//! melting it and boiling its vapour share takes (a kg of rock about
//! VAP_SHARE x 8 MJ to vapour plus the rest x 1.6 MJ to melt), and goes back
//! up the shaft's own axis as a jet of droplets (a beam carries next to no
//! momentum: the plume leaves along the shaft, back up the beam). The
//! droplets come down round the mouth as beads of the rock's glass; the
//! vapour share does too where there is air, and escapes where there isn't.
//! Its walls, paid for out of the same energy, melt to the rock's glass (a
//! material of its own, the same density and makeup: see
//! `MaterialTable::generate_glasses`), one cell thick (more on the lever,
//! `ion_lining`), glowing then cooling. Water and ice leave as steam. Too
//! weak to boil rock, it only melts its spot to glass; strong enough that
//! the vapour's pressure beats the rock, each pulse spalls the walls too.
//! It fires in pulses (a duty cycle), and can sweep along the ground,
//! cutting a trench. Every cell is moved or booked as vented: nothing is
//! made.
use super::*;
use crate::world::Look;

/// The share of the beam's power that reaches the ground (the device's;
/// the rest heats the air channel).
const ION_GROUND_SHARE: f64 = 0.9;
/// Energy to take out a kg of rock: its vapour share boiled, the rest
/// melted (J/kg); ice and water, all to steam.
const VAP_SHARE: f64 = 0.3;
const E_VAP_J_KG: f64 = 8.0e6;
const E_MELT_J_KG: f64 = 1.6e6;
const E_STEAM_J_KG: f64 = 3.0e6;
/// Below this intensity (W/m2) the rock radiates away what it gets: it only
/// melts. Above BLOWOUT_W_M2 the vapour's pressure beats the rock.
const MIN_W_M2: f64 = 1.0e7;
const BLOWOUT_W_M2: f64 = 7.5e11;
/// The jet's speed back up the shaft (m/s, a spread round it). The
/// vapour's recoil at the face is some 1e8 Pa; shared over the vapour and
/// melt it drives that is some 300 m/s out of the mouth (build accuracy
/// critic, 9 Dec: it was 35-50, too slow to climb out of a deep shaft).
const JET_MPS: f64 = 300.0;
/// How thick a glazed skin the beam truly pays to melt (m): heat reaches
/// some sqrt(kappa t), 5 mm in 20 s. The game draws a whole 1 m cell of
/// glass (and the lever more): the rest is drawn, not paid for (build
/// accuracy critic, 9 Dec: paying for 1 m was 23% of its energy, and the
/// lever made the shaft shallower).
const SKIN_PAID_M: f64 = 0.005;
/// What it costs to break rock out of the mouth's funnel and throw it
/// (J/kg): fracture and the throw, not melting (a jet at 150 m/s is
/// 0.01 MJ/kg; broken loose by the vapour's pressure).
const E_BREAK_J_KG: f64 = 0.15e6;
/// How deep the mouth's funnel reaches (beam widths).
const MOUTH_DEEP_W: f64 = 3.0;
/// The share of the core's droplets thrown out sideways in the crown, not
/// up the axis.
const CROWN_SHARE: f64 = 0.45;
/// How far down its axis a beam's energy is followed in a tick (m).
const MARCH_MAX_M: f64 = 6000.0;
/// The most cells a beam takes out in a tick.
const ION_CELLS_TICK: usize = 6000;

/// A beam called in: its power (GW, of which ION_GROUND_SHARE reaches the
/// ground), width (m), time on target (s), angle over the level (degrees)
/// and which way along the ground it leans (+1 or -1); its pulses (s from
/// one to the next, and the share of each it is on: 1 continuous); and how
/// fast it sweeps along the ground (m/s, 0 for a shaft; signed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IonBeam {
    pub power_gw: f64,
    pub width_m: f64,
    pub dur_s: f64,
    pub angle_deg: f64,
    pub heading: f64,
    pub period_s: f64,
    pub duty: f64,
    pub sweep_mps: f64,
}

impl Default for IonBeam {
    /// 20 TW, 6 m, 20 s, straight down, pulsing at 0.8 s half on.
    fn default() -> Self {
        IonBeam { power_gw: 20_000.0, width_m: 6.0, dur_s: 20.0, angle_deg: 90.0, heading: 1.0, period_s: 0.8, duty: 0.5, sweep_mps: 0.0 }
    }
}

impl IonBeam {
    /// Its way into the ground at `ground`.
    pub fn way(&self, ground: (f64, f64)) -> (f64, f64) {
        let u = unit_of(ground);
        let t = (-u.1 * self.heading.signum(), u.0 * self.heading.signum());
        let a = self.angle_deg.clamp(5.0, 90.0).to_radians();
        (-u.0 * a.sin() + t.0 * a.cos(), -u.1 * a.sin() + t.1 * a.cos())
    }

    /// The power reaching the ground (W), averaged over its pulses.
    pub fn ground_w(&self) -> f64 {
        self.power_gw * 1.0e9 * ION_GROUND_SHARE
    }

    /// Its intensity on the ground while on (W/m2).
    pub fn intensity(&self) -> f64 {
        let a = std::f64::consts::PI * self.width_m.max(0.5).powi(2) / 4.0;
        self.ground_w() / self.duty.clamp(0.05, 1.0) / a
    }

    /// Whether it is on at `t` s after it came on (its pulses).
    pub fn on_at(&self, t: f64) -> bool {
        self.duty >= 0.999 || (t / self.period_s.max(0.05)).fract() < self.duty
    }
}

/// For the screen: a beam called in, when its precharge starts and when it
/// reaches the ground.
#[derive(Clone, Copy, Debug)]
pub struct IonShow {
    pub id: u64,
    pub beam: IonBeam,
    pub t_pre: f64,
    pub t_on: f64,
    pub entry: (f64, f64),
    pub way: (f64, f64),
    pub air: bool,
}

/// For the screen, each tick: a beam's foot now (where it enters, its way,
/// how far down its shaft's face is, m), whether it is on, the energy it
/// has put in so far (J), and whether it is done.
#[derive(Clone, Copy, Debug)]
pub struct IonNow {
    pub id: u64,
    pub entry: (f64, f64),
    pub way: (f64, f64),
    pub front: f64,
    pub on: bool,
    pub energy_j: f64,
    pub done: bool,
}

/// For the screen: something a beam did (first contact, a pulse, steam out
/// of the mouth, switched off), where and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IonEventKind {
    Contact,
    Pulse,
    Steam,
    End,
}

#[derive(Clone, Copy, Debug)]
pub struct IonEvent {
    pub id: u64,
    pub kind: IonEventKind,
    pub at: (f64, f64),
    pub t: f64,
    pub size: f32,
}

/// A beam at work.
pub(super) struct IonJob {
    id: u64,
    beam: IonBeam,
    over: (f64, f64),
    t_on: f64,
    entry: (f64, f64),
    way: (f64, f64),
    front: f64,
    carry_j: f64,
    energy_j: f64,
    pulse: i64,
    /// Whether this pulse's spall is still to come (once a pulse).
    spall: bool,
    steam_t: f64,
    contact: bool,
    seed: u64,
}

const PRECHARGE_S: f64 = 1.0;

impl Sim {
    /// A beam called in on the ground under `over`, coming on `lead_s` game
    /// seconds from now (after its precharge): the screen is told.
    pub fn ion_call(&mut self, over: (f64, f64), beam: IonBeam, lead_s: f64) {
        let t_on = self.time() + lead_s.max(PRECHARGE_S);
        let a = over.1.atan2(over.0);
        let g = self.ground_at(a, true);
        let entry = (a.cos() * g, a.sin() * g);
        let id = hash(self.tick, cell_of(over).0, cell_of(over).1, 0x10C4);
        let way = beam.way(entry);
        if self.ion_shows.len() < 64 {
            self.ion_shows.push(IonShow { id, beam, t_pre: t_on - PRECHARGE_S, t_on, entry, way, air: self.has_air() });
        }
        self.ion_jobs.push(IonJob { id, beam, over, t_on, entry, way, front: 0.0, carry_j: 0.0, energy_j: 0.0, pulse: -1, spall: false, steam_t: -1e9, contact: false, seed: id });
    }

    /// The beams at work (each tick).
    pub(super) fn ion_work(&mut self) {
        if self.ion_jobs.is_empty() {
            return;
        }
        let now = self.time();
        let dt = self.eco.tick_s;
        let mut jobs = std::mem::take(&mut self.ion_jobs);
        let mut keep = Vec::new();
        self.ion_now.clear();
        for mut j in jobs.drain(..) {
            if now < j.t_on {
                keep.push(j);
                continue;
            }
            let age = now - j.t_on;
            if age > j.beam.dur_s {
                self.ion_events.push(IonEvent { id: j.id, kind: IonEventKind::End, at: j.entry, t: now, size: j.beam.width_m as f32 });
                self.ion_now.push(IonNow { id: j.id, entry: j.entry, way: j.way, front: j.front, on: false, energy_j: j.energy_j, done: true });
                continue;
            }
            // Sweeping: its spot moves along the ground.
            if j.beam.sweep_mps != 0.0 {
                let a0 = j.over.1.atan2(j.over.0);
                let g0 = len(j.entry).max(1.0);
                let a = a0 + j.beam.sweep_mps * age / g0;
                let g = self.ground_at(a, true);
                j.entry = (a.cos() * g, a.sin() * g);
                j.way = j.beam.way(j.entry);
            }
            let on = j.beam.on_at(age);
            let pulse = (age / j.beam.period_s.max(0.05)).floor() as i64;
            if on && pulse != j.pulse {
                j.pulse = pulse;
                j.spall = true;
                if j.beam.duty < 0.999 {
                    self.ion_events.push(IonEvent { id: j.id, kind: IonEventKind::Pulse, at: j.entry, t: now, size: j.beam.width_m as f32 });
                }
            }
            if on {
                let e = j.beam.ground_w() / j.beam.duty.clamp(0.05, 1.0) * dt;
                j.energy_j += e;
                j.carry_j += e;
                if !j.contact {
                    j.contact = true;
                    self.ion_contact(&j);
                }
                self.ion_bore(&mut j);
            }
            self.ion_now.push(IonNow { id: j.id, entry: j.entry, way: j.way, front: j.front, on, energy_j: j.energy_j, done: false });
            keep.push(j);
        }
        keep.append(&mut self.ion_jobs);
        self.ion_jobs = keep;
    }

    /// First contact: the ground under the spot flashes off as a crown of
    /// droplets, and a ring of dust runs out along the ground.
    fn ion_contact(&mut self, j: &IonJob) {
        self.ion_events.push(IonEvent { id: j.id, kind: IonEventKind::Contact, at: j.entry, t: self.time(), size: j.beam.width_m as f32 });
        let reach = (3.0 * j.beam.width_m + 20.0) * self.spectacle(crate::spectacle::Part::IonContact);
        if self.surges.len() < 64 && self.has_air() {
            self.surges.push(crate::swarm::Surge { x: j.entry.0, y: j.entry.1, t: self.time(), reach_m: reach as f32, tau_s: 0.8, life_s: 6.0, nuclear: false, slide: false });
        }
    }

    /// The beam's energy this tick run down its axis and spent at the face.
    fn ion_bore(&mut self, j: &mut IonJob) {
        let r = 0.5 * j.beam.width_m.max(1.0);
        let lining = self.spectacle(crate::spectacle::Part::IonLining).max(1.0);
        let up = unit_of(j.entry);
        let side = (-j.way.1, j.way.0);
        let weak = j.beam.intensity() < MIN_W_M2;
        let blowout = j.beam.intensity() > BLOWOUT_W_M2;
        let air = self.has_air();
        let mouth = (j.entry.0 + up.0 * 2.0, j.entry.1 + up.1 * 2.0);
        // (The game shows a slice through a round beam: a metre of its core
        // is pi w^2 / 4 of rock where the slice holds w cells, and of its
        // lining a ring 2 pi r round where the slice holds two cells. Each
        // cell taken costs that much more: counted as the slice's cells
        // alone, it bored three times too fast.)
        let core_k = std::f64::consts::PI * j.beam.width_m.max(1.0) / 4.0;
        let ring_k = std::f64::consts::PI * r;
        let mut taken: Vec<(i64, i64)> = Vec::new();
        let mut seen = CellSet::default();
        let mut steam = 0usize;
        // The mouth's funnel: the core widened near the ground (its rock
        // broken out and thrown, not melted), narrowing to the beam's own
        // radius MOUTH_DEEP_W widths down.
        let mouth_k = if blowout { self.spectacle(crate::spectacle::Part::IonMouth) } else { 0.0 };
        let deep = MOUTH_DEEP_W * j.beam.width_m.max(1.0);
        let flare = |s: f64| -> f64 { mouth_k * r * (1.0 - s.max(0.0) / deep).max(0.0).powf(1.5) };
        let mut broken = CellSet::default();
        // From a little over the ground down its axis, half a metre at a
        // time, until the energy runs out.
        let mut s = -2.0;
        'march: while s < MARCH_MAX_M && j.carry_j > 0.0 && taken.len() < ION_CELLS_TICK {
            let rs = r + flare(s);
            let k_max = (rs + lining + 1.0).ceil() as i64 * 2;
            // The beam's cross-section here, then its lining.
            for pass in 0..2 {
                for k in -k_max..=k_max {
                    let x = k as f64 * 0.5;
                    let across = x.abs();
                    let core = across <= rs;
                    if (pass == 0) != core || across > rs + lining + 0.5 {
                        continue;
                    }
                    let p = (j.entry.0 + j.way.0 * s + side.0 * x, j.entry.1 + j.way.1 * s + side.1 * x);
                    let c = cell_of(p);
                    if !seen.insert(c) {
                        continue;
                    }
                    let m = self.world.material(c.0, c.1);
                    if m == VACUUM || self.pour.holds(c) {
                        continue;
                    }
                    let mat = self.world.planet.mats.get(m);
                    if core && !weak && across > r {
                        // The funnel: broken out, thrown as rock.
                        if !matches!(mat.state, State::Solid | State::Powder) {
                            continue;
                        }
                        let cost = ring_k * mat.density * E_BREAK_J_KG;
                        if j.carry_j < cost {
                            break 'march;
                        }
                        j.carry_j -= cost;
                        broken.insert(c);
                        taken.push(c);
                        continue;
                    }
                    if core && !weak {
                        let wet = matches!(mat.state, State::Liquid | State::Gas) || mat.name.contains("ice") || mat.name == "water";
                        let cost = core_k * mat.density * if wet { E_STEAM_J_KG } else { VAP_SHARE * E_VAP_J_KG + (1.0 - VAP_SHARE) * E_MELT_J_KG };
                        if j.carry_j < cost {
                            break 'march;
                        }
                        j.carry_j -= cost;
                        if wet {
                            steam += 1;
                            if let Some(m) = self.world.lift_cell(c.0, c.1) {
                                self.cell_lifted(c);
                                self.world.send_up_aloft(m);
                            }
                            continue;
                        }
                        j.front = j.front.max(s);
                        taken.push(c);
                    } else if self.world.look(c.0, c.1) != Look::GLASS && self.world.look(c.0, c.1) != Look::MELT && matches!(mat.state, State::Solid | State::Powder) {
                        // Its wall: melted to the rock's glass, paid for.
                        let cost = ring_k * SKIN_PAID_M * mat.density * E_MELT_J_KG;
                        if j.carry_j < cost {
                            break 'march;
                        }
                        j.carry_j -= cost;
                        if let Some(g) = self.world.planet.mats.glass_of(m) {
                            self.world.change_cell(c.0, c.1, g);
                        }
                        self.loose.remove(&c);
                        self.world.set_look(c.0, c.1, Look::MELT);
                        if self.sandbox.detail(c) <= 1 {
                            self.sandbox.heat_cell(&self.world, c, super::sapper::MELT_K);
                        }
                        let cool = self.ticks(super::sapper::MELT_COOL_S * (0.7 + 0.6 * crate::noise::unit(hash(j.seed, c.0, c.1, 21))));
                        self.melt.push_back((self.tick + cool, c));
                        if weak {
                            // (Too weak to boil the rock: its spot only melts.)
                            break 'march;
                        }
                    }
                }
            }
            s += 0.5;
        }
        if steam > 0 && self.time() - j.steam_t > 1.5 {
            j.steam_t = self.time();
            self.ion_events.push(IonEvent { id: j.id, kind: IonEventKind::Steam, at: j.entry, t: self.time(), size: steam as f32 });
        }
        // Too strong: the vapour's pressure spalls the walls by the face
        // once a pulse, from the lining outward, thrown out with the jet as
        // broken rock (not glass: it never melted).
        let first_spalled = taken.len();
        if blowout && !taken.is_empty() && j.spall {
            j.spall = false;
            let face = j.front;
            for k in [-1.0f64, 1.0] {
                for d in 0..(r.ceil() as i64) {
                    let x = k * (r + 0.5 + d as f64);
                    for t in 0..3 {
                        let p = (j.entry.0 + j.way.0 * (face - t as f64) + side.0 * x, j.entry.1 + j.way.1 * (face - t as f64) + side.1 * x);
                        let c = cell_of(p);
                        if self.world.material(c.0, c.1) != VACUUM && seen.insert(c) && crate::noise::unit(hash(j.seed, c.0, c.1, 0xB10)) < 0.3 {
                            taken.push(c);
                        }
                    }
                }
            }
        }
        // What it took out: to the rock's glass, and up the shaft's axis as a
        // jet of droplets (the vapour share escaping where there is no air).
        let back = (-j.way.0, -j.way.1);
        let mut pieces = Vec::new();
        for (n, c) in taken.into_iter().enumerate() {
            let m = self.world.material(c.0, c.1);
            if m == VACUUM {
                continue;
            }
            let u = |s: i64| crate::noise::unit(hash(j.seed ^ self.tick, c.0, c.1 ^ s, 0x10C5));
            if !air && u(0) < VAP_SHARE {
                if let Some(m) = self.world.lift_cell(c.0, c.1) {
                    self.cell_lifted(c);
                    self.world.send_up_aloft(m);
                }
                continue;
            }
            let rock = n >= first_spalled || broken.contains(&c);
            if !rock {
                if let Some(g) = self.world.planet.mats.glass_of(m) {
                    self.world.change_cell(c.0, c.1, g);
                }
            }
            let k_spray = self.spectacle(crate::spectacle::Part::IonSpray);
            // Which side of the axis it was on.
            let off = (c.0 as f64 + 0.5 - j.entry.0) * side.0 + (c.1 as f64 + 0.5 - j.entry.1) * side.1;
            let sgn = if off.abs() > 0.3 { off.signum() } else if u(3) < 0.5 { -1.0 } else { 1.0 };
            let vel = if rock || u(4) < CROWN_SHARE {
                // The crown: out of the mouth to its side, 20-65 degrees off
                // straight up, slower (Benjamin, 9 Dec: "more outward
                // ejection on the sides").
                let a = (20.0 + 45.0 * u(5)).to_radians();
                let v = JET_MPS * (0.15 + 0.45 * u(1)) * k_spray;
                let (ca, sa) = (a.cos(), a.sin());
                (up.0 * ca * v + side.0 * sgn * sa * v, up.1 * ca * v + side.1 * sgn * sa * v)
            } else {
                let v = JET_MPS * (0.5 + 0.9 * u(1)) * k_spray;
                let spread = (u(2) - 0.5) * 0.3 * v;
                (back.0 * v + side.0 * spread + up.0 * 0.2 * v, back.1 * v + side.1 * spread + up.1 * 0.2 * v)
            };
            pieces.push(Ejecta::thrown(self.tick, vec![c], mouth, vel, 0.0));
        }
        if !pieces.is_empty() {
            self.eject.extend(pieces);
            self.eject.make_contiguous().sort_by_key(|e| e.due);
        }
    }

    /// Beams called in since the screen last looked, each tick's beams, and
    /// what they did: taken for the screen.
    pub fn take_ion(&mut self) -> (Vec<IonShow>, Vec<IonNow>, Vec<IonEvent>) {
        (std::mem::take(&mut self.ion_shows), self.ion_now.clone(), std::mem::take(&mut self.ion_events))
    }

    /// Whether any beam is at work or waiting to come on.
    pub fn ions_pending(&self) -> usize {
        self.ion_jobs.len()
    }
}
